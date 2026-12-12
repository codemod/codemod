# vscode-languageserver-node 8d9149c (5023488) 4/10, WALL 0.5s, ENTRY 40 functions (62 labels). TS monorepo linked only by tsconfig project references (root tsconfig.json references 9 packages; no package.json workspaces; the repo's own `npm run symlink` script links them into node_modules). Dependencies not installed.
q5 callers server createConnection ✓ 2 (node and browser main, both through the `createCommonConnection` alias); q6 entry createProtocolConnection ✓ vscode-languageserver-protocol#createProtocolConnection; q7 refs TextDocuments ✓ 15 = rg; q8 uses result ✓ :265
q1 def `createProtocolConnection` in server/src/node/main.ts:261 WRONG (T16): stops at the import binding :15; expected protocol/src/node/main.ts:14 through 'vscode-languageserver-protocol/node'.
q2 callers protocol node createProtocolConnection WRONG (T16): the 6 protocol tests are right, misses server/src/node/main.ts:261 (the one caller in another package).
q3 callers protocol common createProtocolConnection WRONG (T16): 0, expected client/src/common/client.ts:2558 (imports from 'vscode-languageserver-protocol').
q4 def `createMessageConnection` in protocol/src/common/connection.ts:231 WRONG (T16): import binding :9; expected jsonrpc/src/common/connection.ts:607.
q9 callers jsonrpc common createMessageConnection WRONG (T16): the 2 jsonrpc callers are right, misses protocol/src/common/connection.ts:231.
q10 def `createProtocolConnection` in client/src/common/client.ts:2558 WRONG (T16): import binding :21; expected protocol/src/common/connection.ts:227.
Fixture ts-project-refs-refs (references only) fails; ts-project-refs-workspaces (same files plus a "workspaces" field) is right on every build.
