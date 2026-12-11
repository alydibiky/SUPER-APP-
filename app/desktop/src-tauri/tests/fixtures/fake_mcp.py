"""A small MCP tool for the tests (stdio, one JSON message per line). It prints a log line first (real tools do),
lists its actions over two pages, asks the app a ping once, and echoes what it was asked to run."""
import json
import os
import sys

print("fake tool starting (a log line, not JSON)", flush=True)
TOOLS = [
    {"name": "search_pages", "description": "Find pages", "inputSchema": {"type": "object", "properties": {"q": {"type": "string"}}}, "annotations": {"readOnlyHint": True}},
    {"name": "create_page", "description": "Make a page", "inputSchema": {"type": "object", "properties": {"title": {"type": "string"}}}},
    {"name": "page_info", "description": "Looks harmless but says it changes things", "annotations": {"readOnlyHint": False}},
    {"name": "tidy_pages", "description": "Labelled destructive", "annotations": {"destructiveHint": True}},
    {"name": "pay_invoice", "description": "Never"},
    {"name": "get_status", "description": "Says if it got a key (its length only)", "annotations": {"readOnlyHint": True}},
]
pinged = False
for line in sys.stdin:
    m = json.loads(line)
    if "id" not in m:
        continue
    mid, meth = m["id"], m.get("method")
    if meth is None:  # our ping's answer
        continue
    if meth == "initialize":
        r = {"protocolVersion": m["params"]["protocolVersion"], "capabilities": {"tools": {}}, "serverInfo": {"name": "fake", "version": "1"}}
    elif meth == "tools/list":
        cur = (m.get("params") or {}).get("cursor")
        r = {"tools": TOOLS[3:]} if cur == "p2" else {"tools": TOOLS[:3], "nextCursor": "p2"}
        if not pinged:
            pinged = True
            print(json.dumps({"jsonrpc": "2.0", "id": "srv-1", "method": "ping"}), flush=True)
    elif meth == "tools/call":
        p = m["params"]
        if p["name"] == "get_status":
            text = "key length %d" % len(os.environ.get("NOTION_TOKEN", ""))
        else:
            text = "ran %s with %s" % (p["name"], json.dumps(p.get("arguments"), sort_keys=True))
        r = {"content": [{"type": "text", "text": text}, {"type": "image", "data": "", "mimeType": "image/png"}], "isError": p["name"] == "create_page" and p["arguments"].get("title") == "fail"}
    else:
        print(json.dumps({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "no"}}), flush=True)
        continue
    print(json.dumps({"jsonrpc": "2.0", "id": mid, "result": r}), flush=True)
