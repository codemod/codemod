import * as AWS from "aws-sdk";

const s3 = new AWS.S3();

export async function upload(Key: string, Body: Buffer) {
  const { Location } = await s3.upload({ Bucket: "files", Key, Body }, { partSize: 10 * 1024 * 1024 }).promise();
  return Location;
}
