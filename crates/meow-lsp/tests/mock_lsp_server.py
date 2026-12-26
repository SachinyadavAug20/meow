#!/usr/bin/env python3
"""Mock LSP server for e2e testing.

Speaks JSON-RPC 2.0 over stdio with Content-Length framing.
Handles initialize, initialized, didOpen/didChange (publishes diagnostics),
hover, definition, completion, rename, formatting, shutdown, exit.
"""

import json
import os
import sys


def read_frame(stdin):
    """Read one Content-Length-framed message from stdin."""
    length = None
    while True:
        line = stdin.readline()
        if not line:
            return None
        stripped = line.strip()
        if not stripped:
            if length is not None:
                break
            continue
        if stripped.lower().startswith(b"content-length:"):
            try:
                length = int(stripped.split(b":", 1)[1].strip())
            except ValueError:
                return None
    if length is None or length <= 0:
        return None
    chunks = []
    remaining = length
    while remaining > 0:
        chunk = stdin.read(remaining)
        if not chunk:
            return None
        chunks.append(chunk)
        remaining -= len(chunk)
    return json.loads(b"".join(chunks).decode("utf-8"))


def write_frame(stdout, msg):
    """Write one Content-Length-framed message to stdout."""
    body = json.dumps(msg).encode("utf-8")
    header = f"Content-Length: {len(body)}\r\n\r\n".encode("utf-8")
    stdout.write(header + body)
    stdout.flush()


def main():
    debug_log = (
        open("/tmp/mock_lsp_debug.log", "a")
        if os.environ.get("MEOW_LSP_DEBUG")
        else None
    )
    if debug_log:
        debug_log.write("[mock server] started\n")
        debug_log.flush()

    stdin = sys.stdin.buffer
    stdout = sys.stdout.buffer
    opened_uri = "file:///test/main.c"

    while True:
        msg = read_frame(stdin)
        if msg is None:
            break

        method = msg.get("method", "")
        msg_id = msg.get("id")
        if debug_log:
            debug_log.write(f"[mock server] received: {method} id={msg_id}\n")
            debug_log.flush()

        if method == "initialize":
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "id": msg_id,
                "result": {
                    "capabilities": {
                        "hoverProvider": True,
                        "definitionProvider": True,
                        "completionProvider": {"triggerCharacters": [".", ":"]},
                        "documentFormattingProvider": True,
                        "renameProvider": True,
                    }
                },
            })
        elif method == "initialized":
            pass
        elif method in ("textDocument/didOpen", "textDocument/didChange"):
            td = msg.get("params", {}).get("textDocument", {})
            if isinstance(td, dict) and td.get("uri"):
                opened_uri = td["uri"]
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "method": "textDocument/publishDiagnostics",
                "params": {
                    "uri": opened_uri,
                    "diagnostics": [
                        {
                            "range": {
                                "start": {"line": 0, "character": 0},
                                "end": {"line": 0, "character": 1},
                            },
                            "severity": 1,
                            "message": "mock error",
                        }
                    ],
                },
            })
        elif method == "textDocument/hover":
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "id": msg_id,
                "result": {
                    "contents": {
                        "kind": "markdown",
                        "value": "# Mock Hover\n\nThis is a mock hover response.",
                    },
                    "range": {
                        "start": {"line": 0, "character": 0},
                        "end": {"line": 0, "character": 5},
                    },
                },
            })
        elif method == "textDocument/definition":
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "id": msg_id,
                "result": [
                    {
                        "uri": "file:///test/lib.c",
                        "range": {
                            "start": {"line": 10, "character": 4},
                            "end": {"line": 10, "character": 8},
                        },
                    }
                ],
            })
        elif method == "textDocument/completion":
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "id": msg_id,
                "result": {
                    "isIncomplete": False,
                    "items": [
                        {
                            "label": "mock_fn",
                            "kind": 2,
                            "detail": "Mock function",
                            "insertText": "mock_fn",
                        },
                        {
                            "label": "mock_struct",
                            "kind": 3,
                            "detail": "Mock struct",
                            "insertText": "mock_struct",
                        },
                    ],
                },
            })
        elif method == "textDocument/rename":
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "id": msg_id,
                "result": {
                    "changes": {
                        opened_uri: [
                            {
                                "range": {
                                    "start": {"line": 0, "character": 0},
                                    "end": {"line": 0, "character": 1},
                                },
                                "newText": "renamed",
                            }
                        ],
                    },
                },
            })
        elif method == "textDocument/formatting":
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "id": msg_id,
                "result": [],
            })
        elif method == "shutdown":
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "id": msg_id,
                "result": None,
            })
        elif method == "exit":
            break

    if debug_log:
        debug_log.close()


if __name__ == "__main__":
    main()
