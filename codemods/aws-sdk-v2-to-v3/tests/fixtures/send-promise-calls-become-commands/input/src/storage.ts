import AWS from "aws-sdk";

const s3 = new AWS.S3({ region: "eu-west-1" });

export async function save(key: string, body: string) {
  await s3.putObject({ Bucket: "files", Key: key, Body: body }).promise();
  const { Contents } = await s3.listObjectsV2({ Bucket: "files" }).promise();
  return Contents;
}

export const remove = (Key: string) => s3.deleteObject({ Bucket: "files", Key }).promise();
