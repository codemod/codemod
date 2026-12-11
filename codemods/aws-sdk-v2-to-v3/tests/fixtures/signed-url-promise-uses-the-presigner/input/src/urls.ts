import { S3 } from "aws-sdk";

const s3 = new S3();

export const downloadUrl = (Key: string) => s3.getSignedUrlPromise("getObject", { Bucket: "files", Key, Expires: 300 });

export function uploadUrl(Key: string) {
  return s3.getSignedUrl("putObject", { Bucket: "files", Key });
}
