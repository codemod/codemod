import { S3Client, ListBucketsCommand } from "@aws-sdk/client-s3";

export const modern = new S3Client({});
const legacy = new S3Client();

export const list = () => legacy.send(new ListBucketsCommand({}));
