#!/bin/bash
# Mock LSP server for e2e testing.
# Speaks JSON-RPC 2.0 over stdio with Content-Length framing.

read_headers() {
    local line
    local len=0
    while IFS= read -r line; do
        line="${line%$'\r'}"
        if [[ -z "$line" ]]; then
            break
        fi
        if [[ "$line" =~ ^[Cc]ontent-[Ll]ength:[[:space:]]*([0-9]+) ]]; then
            len=${BASH_REMATCH[1]}
        fi
    done
    echo "$len"
}

while true; do
    len=$(read_headers)
    if [[ -z "$len" ]]; then
        break
    fi
    # Read body
    body=$(dd bs=1 count="$len" 2>/dev/null)
    
    method=$(echo "$body" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('method',''))" 2>/dev/null)
    msg_id=$(echo "$body" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('id','null'))" 2>/dev/null)

    if [[ "$method" == "initialize" ]]; then
        resp='{"jsonrpc":"2.0","id":'$msg_id',"result":{"capabilities":{"hoverProvider":true,"definitionProvider":true,"completionProvider":{"triggerCharacters":[".",":"]},"documentFormattingProvider":true,"renameProvider":true}}}'
        printf 'Content-Length: %d\r\n\r\n%s' "${#resp}" "$resp"
    elif [[ "$method" == "initialized" ]]; then
        : # notification, no response
    elif [[ "$method" == "textDocument/didOpen" || "$method" == "textDocument/didChange" ]]; then
        # Publish diagnostics
        notif='{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///test/main.c","diagnostics":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},"severity":1,"message":"mock error"}]}}}'
        printf 'Content-Length: %d\r\n\r\n%s' "${#notif}" "$notif"
    elif [[ "$method" == "textDocument/hover" ]]; then
        resp='{"jsonrpc":"2.0","id":'$msg_id',"result":{"contents":{"kind":"markdown","value":"# Mock Hover\n\nThis is a mock hover response."},"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":5}}}}'
        printf 'Content-Length: %d\r\n\r\n%s' "${#resp}" "$resp"
    elif [[ "$method" == "textDocument/definition" ]]; then
        resp='{"jsonrpc":"2.0","id":'$msg_id',"result":[{"uri":"file:///test/lib.c","range":{"start":{"line":10,"character":4},"end":{"line":10,"character":8}}}]}'
        printf 'Content-Length: %d\r\n\r\n%s' "${#resp}" "$resp"
    elif [[ "$method" == "textDocument/completion" ]]; then
        resp='{"jsonrpc":"2.0","id":'$msg_id',"result":{"isIncomplete":false,"items":[{"label":"mock_fn","kind":2,"detail":"Mock function","insertText":"mock_fn"},{"label":"mock_struct","kind":3,"detail":"Mock struct","insertText":"mock_struct"}]}}'
        printf 'Content-Length: %d\r\n\r\n%s' "${#resp}" "$resp"
    elif [[ "$method" == "textDocument/rename" ]]; then
        resp='{"jsonrpc":"2.0","id":'$msg_id',"result":{"changes":{"file:///test/main.c":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},"newText":"renamed"}]}}}'
        printf 'Content-Length: %d\r\n\r\n%s' "${#resp}" "$resp"
    elif [[ "$method" == "textDocument/formatting" ]]; then
        resp='{"jsonrpc":"2.0","id":'$msg_id',"result":[]}'
        printf 'Content-Length: %d\r\n\r\n%s' "${#resp}" "$resp"
    elif [[ "$method" == "shutdown" ]]; then
        resp='{"jsonrpc":"2.0","id":'$msg_id',"result":null}'
        printf 'Content-Length: %d\r\n\r\n%s' "${#resp}" "$resp"
    elif [[ "$method" == "exit" ]]; then
        break
    fi
done
