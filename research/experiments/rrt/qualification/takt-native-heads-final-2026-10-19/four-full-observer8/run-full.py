from pathlib import Path
import datetime,hashlib,json,os,subprocess,time
out=Path(__file__).resolve().parent
launch=json.loads((out/"launch-template.json").read_text())
for f in launch["control_harness_inputs"]:assert hashlib.sha256(Path(f["path"]).read_bytes()).hexdigest()==f["sha256"],f["path"]
assert hashlib.sha256(Path(launch["control"]["path"]).read_bytes()).hexdigest()==launch["control"]["sha256"]
artifact=Path(launch["artifact"])/"reactor_cell.wasm"
assert hashlib.sha256(artifact.read_bytes()).hexdigest()=="ee760e76239c0c937b3b1a7921313b5dfe9a7fa0a2f20a9bf02ea255accbfafb"
launch["started_at"]=datetime.datetime.now(datetime.timezone.utc).isoformat()
(out/"launch.json").write_text(json.dumps(launch,indent=2)+"\n")
start=time.monotonic()
with (out/"run.log").open("wb") as log:
 status=subprocess.run(launch["command"],cwd=launch["cwd"],env={**os.environ,"TAKT_BUILD_DIR":launch["artifact"]},stdout=log,stderr=subprocess.STDOUT).returncode
changed=[f["path"] for f in launch["control_harness_inputs"] if hashlib.sha256(Path(f["path"]).read_bytes()).hexdigest()!=f["sha256"]]
receipt={**launch,"wall_seconds":time.monotonic()-start,"returncode":status,"changed_harness_inputs":changed}
(out/"process-receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
print(json.dumps(receipt),flush=True)
raise SystemExit(status or bool(changed))
