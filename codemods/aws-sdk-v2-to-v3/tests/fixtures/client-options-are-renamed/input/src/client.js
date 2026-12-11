import AWS from "aws-sdk";

export const s3 = new AWS.S3({
  apiVersion: "2006-03-01",
  signatureVersion: "v4",
  s3ForcePathStyle: true,
  endpoint: process.env.S3_ENDPOINT,
  accessKeyId: process.env.KEY,
  secretAccessKey: process.env.SECRET,
  maxRetries: 2,
  httpOptions: { timeout: 5000 },
});

export const db = new AWS.DynamoDB.DocumentClient({ region: "us-east-1", convertEmptyValues: true });
