# aws-sdk-v2-to-v3

Moves AWS SDK for JavaScript v2 code for S3 and DynamoDB to v3: `new AWS.S3()` becomes `new S3Client()`, `new AWS.DynamoDB()` becomes `new DynamoDBClient()`, `new AWS.DynamoDB.DocumentClient()` becomes `DynamoDBDocumentClient.from(...)` from `@aws-sdk/lib-dynamodb`, and `client.op(params).promise()` becomes `client.send(new OpCommand(params))`. Anything without a safe one-to-one replacement is left in place and listed in the workflow output.

AWS publishes an official transform, [`aws-sdk-js-codemod`](https://github.com/aws/aws-sdk-js-codemod) (`-t v2-to-v3`), which covers every service and moves code to the aggregated clients (`new S3()`, `DynamoDBDocument`). The registry also has a community `aws-sdk-v2-to-v3` 0.0.1. This one covers S3 and DynamoDB only, moves code to the command clients, keeps the DocumentClient's v2 marshalling, and lists each change it can't make safely instead of making it. See [Validation](#validation) for a side-by-side run.

```js
// before
'use strict'

const AWS = require('aws-sdk')

const dynamoDb = new AWS.DynamoDB.DocumentClient()

module.exports.get = async (event) => {
  const result = await dynamoDb.get({ TableName: process.env.TABLE, Key: { id: event.id } }).promise()
  await dynamoDb.update({
    TableName: process.env.TABLE,
    Key: { id: event.id },
    UpdateExpression: 'ADD tags :tags',
    ExpressionAttributeValues: { ':tags': dynamoDb.createSet(['seen']) },
  }).promise()
  const all = await dynamoDb.scan({ TableName: process.env.TABLE }).promise()
  return { item: result.Item, count: all.Count }
}

// after
'use strict'

const { DynamoDBClient } = require('@aws-sdk/client-dynamodb')
const {
  DynamoDBDocumentClient,
  GetCommand,
  ScanCommand,
  UpdateCommand,
} = require('@aws-sdk/lib-dynamodb')

const dynamoDb = DynamoDBDocumentClient.from(new DynamoDBClient(), {
  marshallOptions: { convertClassInstanceToMap: true, removeUndefinedValues: true },
})

module.exports.get = async (event) => {
  const result = await dynamoDb.send(new GetCommand({ TableName: process.env.TABLE, Key: { id: event.id } }))
  await dynamoDb.send(new UpdateCommand({
    TableName: process.env.TABLE,
    Key: { id: event.id },
    UpdateExpression: 'ADD tags :tags',
    ExpressionAttributeValues: { ':tags': new Set(['seen']) },
  }))
  const all = await dynamoDb.send(new ScanCommand({ TableName: process.env.TABLE }))
  return { item: result.Item, count: all.Count }
}
```

## What it handles

- Imports and requires of `aws-sdk`, `aws-sdk/clients/s3` and `aws-sdk/clients/dynamodb`, including `import * as AWS`, `import { S3, DynamoDB }`, `const { DynamoDB } = require(...)` and `DocumentClient` imported from `aws-sdk/clients/dynamodb`. Names no longer used are dropped and v3 imports are added in the file's own style (ESM or `require`, quotes, semicolons), merged into an existing v3 import where there is one.
- Clients: `new AWS.S3(options)` → `new S3Client(options)`, `new AWS.DynamoDB(options)` → `new DynamoDBClient(options)`, and `new AWS.DynamoDB.DocumentClient(options)` → `DynamoDBDocumentClient.from(new DynamoDBClient(options), { marshallOptions: { convertClassInstanceToMap: true, removeUndefinedValues: true } })`. Those two options keep v2's behaviour: the v2 DocumentClient dropped `undefined` values and turned class instances into maps, where v3 throws. `convertEmptyValues` moves into `marshallOptions`, `wrapNumbers` into `unmarshallOptions`, and `service: client` becomes `from(client)`.
- Client options in an object literal: `s3ForcePathStyle` → `forcePathStyle`, `sslEnabled` → `tls`, `useDualstack` → `useDualstackEndpoint`, `s3UseArnRegion` → `useArnRegion`, `maxRetries: n` → `maxAttempts: n + 1`, and `accessKeyId` / `secretAccessKey` / `sessionToken` → `credentials: { ... }`. `apiVersion` and `signatureVersion: "v4"` are dropped.
- Calls on a known client: `client.op(params).promise()` → `client.send(new OpCommand(params))` for every S3 and DynamoDB operation that has a v3 command, and the DocumentClient's `get`, `put`, `update`, `delete`, `query`, `scan`, `batchGet`, `batchWrite`, `transactGet` and `transactWrite` → lib-dynamodb's commands. A file that uses both DynamoDB clients imports the low-level `QueryCommand`, `ScanCommand` and the PartiQL commands as `DynamoDBQueryCommand` and so on, so they don't clash with lib-dynamodb's.
- Callbacks: `client.op(params, callback)` whose result isn't used → `client.send(new OpCommand(params), callback)`, which v3 supports.
- `s3.upload(params, options).promise()` → `new Upload({ client: s3, params, ...options }).done()` from `@aws-sdk/lib-storage`.
- `s3.getSignedUrlPromise("op", { ..., Expires })` → `getSignedUrl(s3, new OpCommand({ ... }), { expiresIn })` from `@aws-sdk/s3-request-presigner`.
- GetObject bodies: `(await s3.getObject(p).promise()).Body.toString(encoding)`, through a variable or a destructured `Body` in the same function, becomes `await ... .Body.transformToString(encoding)`.
- `documentClient.createSet(values)` → `new Set(values)`, and `DynamoDB.Converter.marshall` / `unmarshall` → `@aws-sdk/util-dynamodb`, with the same marshall options as the DocumentClient.
- TypeScript types: `AWS.S3`, `DynamoDB` and `DocumentClient` → the v3 client classes, `S3.GetObjectRequest` / `...Output` → `GetObjectCommandInput` / `...Output`, `DocumentClient.GetItemInput` → `GetCommandInput`, `DocumentClient.AttributeMap` → `Record<string, any>`, and `ClientConfiguration` → `S3ClientConfig` / `DynamoDBClientConfig`.

A call is only rewritten when the receiver is known to be a client: a variable, class field or `this.x` assigned a `new` client, a parameter annotated with a client type, or `new AWS.S3().op(...)` directly. The first step reads every file to find clients created in one module and exported (`module.exports = client`, `exports.x`, `export const`, `export default`), so the handlers that `require("./dynamodb")` or `import { s3 } from "./s3.js"` are migrated too.

`node_modules`, `dist`, `build`, `coverage`, `.next`, `.serverless` and `.d.ts` files are skipped. Running it twice changes nothing.

## What it leaves for review

These stay as they are and are listed under `leftForReview` in the workflow output, with the line:

- `getObject` bodies used any other way (`Body` passed on as a buffer, written to a file, read in a callback): v3 returns a stream. `.createReadStream()` on a request: in v3 the stream is the `Body` of `send`'s result.
- `s3.getSignedUrl(...)` (synchronous in v2, a promise in v3, so callers change), `createPresignedPost` and `waitFor` (v3 has `waitUntil...` functions).
- `s3.upload` with a callback or with `.on("httpUploadProgress")`.
- Requests used as objects (`const req = s3.putObject(p); req.on(...)`), and calls that are neither awaited with `.promise()` nor given a callback.
- `err.code` and `err.statusCode` read in a callback or a `catch` around a rewritten call: v3 errors use `name` and `$metadata.httpStatusCode`.
- Client options passed as a variable, spread or not in the list above (`httpOptions`, `params`). `params` gets its own entry, also when it sits in an options variable in the same function: v2 added those parameters to every call, v3 has no such option, so every call needs them written out (usually `Bucket`).
- `AWS.config.update(...)` and other uses of `AWS.config`, credentials objects (`new AWS.Credentials`, `new AWS.SharedIniFileCredentials`) and other services (`new AWS.SQS()` and so on), which keep the `aws-sdk` import.
- `DynamoDB.Converter.input`, `output` and calls with options, operations v3 dropped (`getBucketLifecycle` and the other non-`Configuration` bucket calls), types with no v3 name (`AWS.AWSError`), and `.promise()` on something it can't tell is a client.
- A file where a name it would import (`GetObjectCommand`, say) is already declared is left whole.

## What it doesn't touch

- Dependencies: add `@aws-sdk/client-s3`, `@aws-sdk/client-dynamodb`, `@aws-sdk/lib-dynamodb`, and where used `@aws-sdk/lib-storage`, `@aws-sdk/s3-request-presigner` and `@aws-sdk/util-dynamodb`; drop `aws-sdk` once nothing in the workflow output still needs it.
- Behaviour that changes with no syntax to rewrite: v3 reads credentials and region in the default provider chain but not from `AWS.config`, and S3 path-style or endpoint settings set globally in v2 now go on each client.
- Code that only formats differently: a chained call split over lines keeps its old indentation. Run your formatter afterwards.

## Validation

Run on two real projects, with the v3 packages at 3.1189.0 and `aws-sdk` 2.1693.0:

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| [serverless/examples](https://github.com/serverless/examples) at 631c073, the last commit before its v3 move | 38 (28 that import `aws-sdk`, 10 handlers that import a shared DocumentClient) | 65: 21 DocumentClients, 7 S3 clients, 30 DocumentClient calls (most with callbacks), 6 S3 calls, 1 `upload` | 42: 26 `error.statusCode` reads, 7 other services, 2 bodies used as buffers, 1 `createReadStream`, 1 `getSignedUrl`, 1 `Converter.output`, 2 options variables, 2 other `AWS` uses | The CRUD handlers of 4 DynamoDB examples (8 calls each), run against a moto server before and after, return the same responses. The S3 replicator copies the object in both. The 2 TypeScript DynamoDB examples type-check against v3 with 0 errors (1 each before, from v2's global `AWS`). No hand changes. |
| [parse-server-s3-adapter](https://github.com/parse-community/parse-server-s3-adapter) at the commit before its v3 move (#231) | 1 | 5: the client, `createBucket`, `deleteObject`, 2 `getObject` | 6: bound `params`, `upload` with a callback, 2 bodies used as buffers, `getSignedUrl`, `AWS.Endpoint` in a spec | As migrated, the calls fail against moto on the reported items: the bound `Bucket` is missing and `upload` is gone. With 6 hand changes for exactly those items (`Bucket` on 4 calls, `new Upload(...).done()`, `Body` to a `Buffer`), `createFile`, `getFileData`, `getFileLocation` and `deleteFile` give the same results as v2. The project's own v3 commit (#231) fixed the same items by hand, using `PutObject` for the upload, and also added `HeadBucket` and an async `getFileLocation`. Its tests mock v2 internals and need MongoDB, so they weren't run. |

A second run on each project changed no files.

Side by side with `aws-sdk-js-codemod` 3.0.2 on the same commits: on serverless/examples it changed 35 files, including the 7 non-S3/DynamoDB services this codemod leaves, and its DynamoDB and S3 handlers pass the same moto runs. It doesn't set the DocumentClient's v2 marshall options, leaves `'use strict';;` in 21 files and moves trailing comments onto lines of their own, and in `aws-node-signed-uploads` it writes `const S3 = new S3({...})` inside the handler, which throws a `ReferenceError` at run time. On parse-server-s3-adapter it added a comment about the `upload` callback and changed nothing else.

## Development

```bash
pnpm install --ignore-workspace
pnpm test          # fixtures, project fixtures across modules, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l tsx src/scripts/migrate.ts tests/fixtures
```

`tests/fixtures` are single-file cases for the migration script. `tests/project-fixtures` run the whole workflow on small multi-file projects, to check that a client created in one module is followed into the modules that import it.

## License

MIT
