"""trace_show.py RUN [REGEX]: the steps and replies of a live run (tmp/qa/trace_RUN.jsonl), without the set-up."""
import json
import re
import sys

run, want = sys.argv[1], re.compile(sys.argv[2] if len(sys.argv) > 2 else "")
last = None
for line in open(f"tmp/qa/trace_{run}.jsonl", encoding="utf-8"):
    name, words, reply = json.loads(line)[:3]
    if not name or not want.search(name) or words[0] in ("fill", "forceload", "close", "wait"):
        continue
    if name != last:
        print(f"\n## {name}")
        last = name
    said = " ".join(reply["chat"]) if reply.get("chat") else json.dumps(reply)
    if words[0] == "inventory":
        said = " ".join(f"{s['part']}={s['item']}{s.get('components', '')}" for s in reply.get("armor", []) if s.get("item"))
    print(f"  {' '.join(map(str, words))[:120]}  =>  {said[:240]}")
