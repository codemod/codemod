import { S3 } from "aws-sdk";

const s3 = new S3();

export async function readText(Key: string) {
  const object = await s3.getObject({ Bucket: "files", Key }).promise();
  return object.Body!.toString("utf-8");
}

export async function readJson(Key: string) {
  const { Body } = await s3.getObject({ Bucket: "files", Key }).promise();
  return JSON.parse(Body?.toString() ?? "{}");
}
