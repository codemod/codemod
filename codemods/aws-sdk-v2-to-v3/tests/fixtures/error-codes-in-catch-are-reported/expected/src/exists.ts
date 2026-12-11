import { HeadObjectCommand, S3Client } from "@aws-sdk/client-s3";

const s3 = new S3Client();

export async function exists(Key: string) {
  try {
    await s3.send(new HeadObjectCommand({ Bucket: "files", Key }));
    return true;
  } catch (error: any) {
    if (error.code === "NotFound") return false;
    throw error;
  }
}
