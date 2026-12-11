import { GetObjectCommand, S3Client } from "@aws-sdk/client-s3";

const s3 = new S3Client();

export async function readText(Key: string) {
  const object = await s3.send(new GetObjectCommand({ Bucket: "files", Key }));
  return await object.Body!.transformToString("utf-8");
}

export async function readJson(Key: string) {
  const { Body } = await s3.send(new GetObjectCommand({ Bucket: "files", Key }));
  return JSON.parse(await Body?.transformToString() ?? "{}");
}
