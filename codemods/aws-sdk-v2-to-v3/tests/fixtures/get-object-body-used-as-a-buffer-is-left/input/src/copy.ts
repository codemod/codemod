import { S3 } from "aws-sdk";

const s3 = new S3();

export async function copy(Key: string) {
  const object = await s3.getObject({ Bucket: "files", Key }).promise();
  await s3.putObject({ Bucket: "backup", Key, Body: object.Body }).promise();
}
