import { s3 } from "./s3.js";
import { ListObjectsV2Command } from "@aws-sdk/client-s3";

export async function names(Bucket: string): Promise<string[]> {
  const page = await s3.send(new ListObjectsV2Command({ Bucket }));
  return (page.Contents ?? []).map((o) => o.Key!);
}
