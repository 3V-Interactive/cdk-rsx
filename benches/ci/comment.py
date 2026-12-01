#!/usr/bin/env python3
"""Trusted workflow_run reporter: validate the tested PR tuple and render JSON."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import urllib.parse
import urllib.request

MARKER = "<!-- newstack-benchmark-summary -->"
REPOSITORY = json.loads(Path(__file__).with_name("config.json").read_text())["repository"]
HEX40 = re.compile(r"[0-9a-f]{40}")
REFRESH_TITLE = re.compile(r"Checks PR #([1-9][0-9]{0,9}) base ([0-9a-f]{40}) head ([0-9a-f]{40})")


def recorded_prs(run):
    """Use GitHub's PR association, or a default-branch refresh's fixed identity."""
    if run.get("repository", {}).get("full_name") != REPOSITORY:
        raise ValueError("Unexpected workflow origin")
    # GitHub may expose the dynamic run-name as `name`. The repository and
    # workflow source path identify the producer; its display title does not.
    if run.get("path", "").split("@", 1)[0] != ".github/workflows/tests.yml":
        raise ValueError("Unexpected workflow identity")
    if run.get("event") == "pull_request":
        return run.get("pull_requests", [])
    if run.get("event") == "workflow_dispatch":
        # Dispatch uses main's workflow definition with a read-only measurement
        # token. Arbitrary branches cannot request a privileged PR comment.
        if run.get("head_branch") != "main":
            return []
        match = REFRESH_TITLE.fullmatch(run.get("display_title", ""))
        if not match:
            return []
        number, base, head = match.groups()
        return [{"number": int(number), "base": {"sha": base}, "head": {"sha": head}}]
    raise ValueError("Unexpected workflow origin")


def associated_pr(run, current, target_base):
    """Validate base, PR head and tested merge; stale runs never replace the comment."""
    recorded = recorded_prs(run)
    if not isinstance(target_base, str) or not HEX40.fullmatch(target_base):
        return None
    if current["base"]["sha"] != target_base:
        return None
    tested = current.get("merge_commit_sha")
    if not isinstance(tested, str) or not HEX40.fullmatch(tested):
        return None
    for entry in recorded:
        if entry["number"] != current["number"] or current.get("state") != "open":
            continue
        if current["base"]["repo"]["full_name"] != REPOSITORY:
            continue
        base, head = entry["base"]["sha"], entry["head"]["sha"]
        if base != current["base"]["sha"] or head != current["head"]["sha"]:
            continue
        # GitHub's run identity may identify the PR head or the merge ref. The
        # result must separately name the exact current merge commit below.
        if run.get("event") == "pull_request" and run.get("head_sha") not in {head, tested}:
            continue
        return base, head, tested
    return None


def current_summary(module, artifacts, revisions, run_url):
    base, pr_head, tested = revisions
    candidates = list(artifacts.rglob("results.json")) if artifacts.exists() else []
    if candidates:
        try:
            return module.summarize(artifacts, base, tested, run_url, pr_head=pr_head)
        except (OSError, ValueError, KeyError, TypeError):
            pass
    # A cancelled/setup-failed run may publish no artifacts. Replace any old
    # green comment with a fixed failure, rather than trusting supplied text.
    value = module.results.document({"source": {"commit": tested, "clean": False}, "sourceUnchanged": None,
        "tasks": [{"id": "checks:results", "suite": "infrastructure", "status": "blocked",
                   "reason": "Checks failed before valid results were published; see workflow logs"}]},
        base=base, pr_head=pr_head, tested=tested)
    return value, module.results.summary(value, run_url)


def source_ready(run, environment):
    if run.get("status") == "completed":
        return True
    # This trusted main-only job runs after the final aggregate. It cannot wait
    # for its own containing workflow to finish before publishing the result.
    return (run.get("status") == "in_progress" and run.get("event") == "workflow_dispatch"
            and run.get("head_branch") == "main" and type(run.get("id")) is int
            and str(run["id"]) == environment.get("GITHUB_RUN_ID")
            and environment.get("GITHUB_JOB") == "report-refresh")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-id", required=True)
    parser.add_argument("--artifacts", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if not re.fullmatch(r"[0-9]+", args.run_id) or os.environ.get("GITHUB_REPOSITORY") != REPOSITORY:
        parser.error("Invalid run or repository")
    token = os.environ["GH_TOKEN"]
    def api(path, payload=None, method=None):
        request = urllib.request.Request("https://api.github.com/repos/" + REPOSITORY + path,
            data=None if payload is None else json.dumps(payload).encode(), method=method,
            headers={"Authorization": "Bearer " + token, "Accept": "application/vnd.github+json",
                     "X-GitHub-Api-Version": "2022-11-28", "Content-Type": "application/json"})
        with urllib.request.urlopen(request, timeout=30) as response:
            return json.load(response)
    run = api(f"/actions/runs/{args.run_id}")
    recorded = recorded_prs(run)
    if not recorded:
        print("No PR comment for a non-PR run")
        return
    if not source_ready(run, os.environ):
        raise ValueError("Check workflow is not complete")
    spec = importlib.util.spec_from_file_location("trusted_benchmark_report", Path(__file__).with_name("report.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    def current_revisions(number):
        pull = api(f"/pulls/{number}")
        branch = urllib.parse.quote(pull["base"]["ref"], safe="")
        target = api(f"/git/ref/heads/{branch}")["object"]["sha"]
        return associated_pr(run, pull, target)
    for entry in recorded:
        number = entry.get("number")
        if type(number) is not int or number <= 0:
            continue
        revisions = current_revisions(number)
        if revisions is None:
            print("Skip closed PR or obsolete tested source")
            continue
        value, markdown = current_summary(module, args.artifacts, revisions,
            f"https://github.com/{REPOSITORY}/actions/runs/{args.run_id}")
        module.results.write_document(value, args.output)
        # Refresh all three identities immediately before writing.
        if current_revisions(number) != revisions:
            print("Skip comparison superseded during report generation")
            continue
        comments, page = [], 1
        while True:
            batch = api(f"/issues/{number}/comments?per_page=100&page={page}")
            comments.extend(batch)
            if len(batch) < 100:
                break
            page += 1
        existing = next((item for item in comments if item.get("user", {}).get("login") == "github-actions[bot]"
                         and item.get("body", "").startswith(MARKER)), None)
        if existing:
            api(f"/issues/comments/{existing['id']}", {"body": markdown}, "PATCH")
        else:
            api(f"/issues/{number}/comments", {"body": markdown}, "POST")


if __name__ == "__main__":
    main()
