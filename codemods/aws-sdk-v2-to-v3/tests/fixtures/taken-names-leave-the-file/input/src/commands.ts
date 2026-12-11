import AWS from "aws-sdk";

class GetObjectCommand {}

const s3 = new AWS.S3();

export const read = (Key: string) => s3.getObject({ Bucket: "files", Key }).promise();
export { GetObjectCommand };
