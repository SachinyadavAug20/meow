#!/usr/bin/env python3
"""Mock LSP server for e2e testing.

Speaks JSON-RPC 2.0 over stdio with Content-Length framing.
Handles initialize, initialized, didOpen/didChange (publishes diagnostics),
hover, definition, completion, rename, formatting, shutdown, exit.
"""

import json
import sys


def read_frame(stdin):
    """Read one Content-Length-framed message from stdin."""
    while True:
        line = stdin.readline()
        if not line:
            return None
        line = line.strip()
        if not line:
            break
        if line.lower().startswith(b"content-length:"):
            try:
                length = int(line.split(b":", 1)[1].strip())
            except ValueError:
                continue
    body = stdin.read(length)
    if not body:
        return None
    return json.loads(body.decode("utf-8"))


def write_frame(stdout, msg):
    """Write one Content-Length-framed message to stdout."""
    body = json.dumps(msg).encode("utf-8")
    header = f"Content-Length: {len(body)}\r\n\r\n".encode("utf-8")
    stdout.write(header + body)
    stdout.flush()


def main():
    log = open("/tmp/mock_lsp_debug.log", "a")
    log.write("[mock server] started\n")
    log.flush()
    stdin = sys.stdin.buffer
    stdout = sys.stdout.buffer

    while True:
        msg = read_frame(stdin)
        if msg is None:
            break

        method = msg.get("method", "")
        msg_id = msg.get("id")
        log.write(f"[mock server] received: {method} id={msg_id}\n")
        log.flush()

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
            pass  # notification, no response
        elif method in ("textDocument/didOpen", "textDocument/didChange"):
            # Publish diagnostics after document opens/changes.
            write_frame(stdout, {
                "jsonrpc": "2.0",
                "method": "textDocument/publishDiagnostics",
                "params": {
                    "uri": "file:///test/main.rs",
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
                        "file:///test/main.rs": [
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
        else:
            # Unknown method, ignore.
            pass


if __name__ == "__main__":
    main()
