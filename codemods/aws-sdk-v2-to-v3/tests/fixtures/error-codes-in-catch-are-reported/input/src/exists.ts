import { S3 } from "aws-sdk";

const s3 = new S3();

export async function exists(Key: string) {
  try {
    await s3.headObject({ Bucket: "files", Key }).promise();
    return true;
  } catch (error: any) {
    if (error.code === "NotFound") return false;
    throw error;
  }
}
