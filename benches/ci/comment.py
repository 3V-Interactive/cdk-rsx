#!/usr/bin/env python3
"""Trusted workflow_run reporter: validate the run/PR, read JSON, update one comment."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import urllib.request

MARKER = "<!-- newstack-benchmark-summary -->"
REPOSITORY = "Neutrinomic/cdk-rsx-harness"


def associated_pr(run, current):
    """An obsolete run must never overwrite the comment for a newer PR head."""
    if run.get("event") != "pull_request" or run.get("repository", {}).get("full_name") != REPOSITORY:
        raise ValueError("Unexpected workflow origin")
    if run.get("name") != "Benchmarks" or run.get("path", "").split("@", 1)[0] != ".github/workflows/benchmarks.yml":
        raise ValueError("Unexpected workflow identity")
    for recorded in run.get("pull_requests", []):
        if recorded["number"] != current["number"] or current.get("state") != "open":
            continue
        if current["base"]["repo"]["full_name"] != REPOSITORY:
            continue
        if recorded["head"]["sha"] != current["head"]["sha"] or recorded["base"]["sha"] != current["base"]["sha"]:
            continue
        return recorded["base"]["sha"], recorded["head"]["sha"]
    return None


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
    if run.get("event") != "pull_request":
        print("No PR comment for a manually dispatched comparison")
        return
    spec = importlib.util.spec_from_file_location("trusted_benchmark_report", Path(__file__).with_name("report.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    for recorded in run.get("pull_requests", []):
        number = recorded.get("number")
        if not isinstance(number, int) or number <= 0:
            continue
        current = api(f"/pulls/{number}")
        revisions = associated_pr(run, current)
        if revisions is None:
            print("Skip closed PR or obsolete comparison")
            continue
        result, markdown = module.summarize(args.artifacts, *revisions,
            f"https://github.com/{REPOSITORY}/actions/runs/{args.run_id}")
        args.output.mkdir(parents=True, exist_ok=True)
        (args.output / "comparison.json").write_text(json.dumps(result, indent=2) + "\n")
        (args.output / "summary.md").write_text(markdown)
        # Recheck immediately before publishing: the head/base may have changed
        # while artifacts were being validated and the summary was rendered.
        if associated_pr(run, api(f"/pulls/{number}")) is None:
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
