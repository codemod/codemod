import {
  GetObjectCommand,
  PutObjectCommand,
  S3Client,
} from "@aws-sdk/client-s3";

const s3 = new S3Client();

export async function copy(Key: string) {
  const object = await s3.send(new GetObjectCommand({ Bucket: "files", Key }));
  await s3.send(new PutObjectCommand({ Bucket: "backup", Key, Body: object.Body }));
}
