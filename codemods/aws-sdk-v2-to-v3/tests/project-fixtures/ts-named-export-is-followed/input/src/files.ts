import { s3 } from "./s3.js";

export async function names(Bucket: string): Promise<string[]> {
  const page = await s3.listObjectsV2({ Bucket }).promise();
  return (page.Contents ?? []).map((o) => o.Key!);
}
