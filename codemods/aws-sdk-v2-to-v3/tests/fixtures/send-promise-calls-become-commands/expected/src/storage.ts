import {
  DeleteObjectCommand,
  ListObjectsV2Command,
  PutObjectCommand,
  S3Client,
} from "@aws-sdk/client-s3";

const s3 = new S3Client({ region: "eu-west-1" });

export async function save(key: string, body: string) {
  await s3.send(new PutObjectCommand({ Bucket: "files", Key: key, Body: body }));
  const { Contents } = await s3.send(new ListObjectsV2Command({ Bucket: "files" }));
  return Contents;
}

export const remove = (Key: string) => s3.send(new DeleteObjectCommand({ Bucket: "files", Key }));
