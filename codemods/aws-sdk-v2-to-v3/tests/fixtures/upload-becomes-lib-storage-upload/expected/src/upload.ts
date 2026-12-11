import { S3Client } from "@aws-sdk/client-s3";
import { Upload } from "@aws-sdk/lib-storage";

const s3 = new S3Client();

export async function upload(Key: string, Body: Buffer) {
  const { Location } = await new Upload({ client: s3, params: { Bucket: "files", Key, Body }, partSize: 10 * 1024 * 1024 }).done();
  return Location;
}
