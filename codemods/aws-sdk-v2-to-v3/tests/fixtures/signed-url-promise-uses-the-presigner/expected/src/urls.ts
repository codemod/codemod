import { GetObjectCommand, S3Client } from "@aws-sdk/client-s3";
import { getSignedUrl } from "@aws-sdk/s3-request-presigner";

const s3 = new S3Client();

export const downloadUrl = (Key: string) => getSignedUrl(s3, new GetObjectCommand({ Bucket: "files", Key }), { expiresIn: 300 });

export function uploadUrl(Key: string) {
  return s3.getSignedUrl("putObject", { Bucket: "files", Key });
}
