# TypeScript timeline: real-repo demo

`UnifiedFileSystem` was a public export of `@codemod-com/filemod`: the package's
`src/index.ts` re-exported it both before and after its source file was renamed. Trace
the later path through the commit that deleted the package:

```ts
import { timeline } from "codemod/semantic";
import { step } from "codemod/workflow";

export default async function main() {
  return await step(timeline(
    "packages/filemod/src/unified-file-system.ts:UnifiedFileSystem",
    { to: "d33c0a37caac209929f1803de91ab714a802e7a0" },
  ));
}
```

To reproduce the measured provider run from the repository root (requires full Git history):

```sh
cargo test -p language-javascript --test timeline_demo -- --ignored --nocapture
```

Measured **405.932 ms** on an Apple Silicon Mac, unoptimized Rust, including Git
subprocesses and OXC parsing but not compilation or workflow startup. The query compared
**8** path commits out of **1,731** first-parent commits in the range.

```json
{
  "from": null,
  "to": "d33c0a37caac209929f1803de91ab714a802e7a0",
  "commitsExamined": 8,
  "events": [
    {
      "commit": "be76face01bc8e97cb729d860bd91523d688cedb",
      "kind": "introduced",
      "before": null,
      "after": {
        "file": "packages/filemod/src/unifiedFileSystem.ts",
        "symbol": "UnifiedFileSystem",
        "kind": "class",
        "line": 26,
        "signature": "class UnifiedFileSystem"
      }
    },
    {
      "commit": "e2277ef8358ccd299783606b96b932d96fa717ef",
      "kind": "moved",
      "before": {
        "file": "packages/filemod/src/unifiedFileSystem.ts",
        "symbol": "UnifiedFileSystem",
        "kind": "class",
        "line": 26,
        "signature": "class UnifiedFileSystem"
      },
      "after": {
        "file": "packages/filemod/src/unified-file-system.ts",
        "symbol": "UnifiedFileSystem",
        "kind": "class",
        "line": 28,
        "signature": "class UnifiedFileSystem"
      }
    },
    {
      "commit": "d33c0a37caac209929f1803de91ab714a802e7a0",
      "kind": "deleted",
      "before": {
        "file": "packages/filemod/src/unified-file-system.ts",
        "symbol": "UnifiedFileSystem",
        "kind": "class",
        "line": 28,
        "signature": "class UnifiedFileSystem"
      },
      "after": null
    }
  ]
}
```

## Next: co-change

Reuse the changed-path rows, per-blob declaration facts and move matches, but compute
one set of changed symbol identities per commit rather than one timeline per symbol.
Add normalized body hashes so implementation edits count and formatting-only edits
do not. Count each unordered pair once per commit, then filter on `minCommits`.
