import { S3Client } from "@aws-sdk/client-s3";
import { S3 } from "aws-sdk";

export const modern = new S3Client({});
const legacy = new S3();

export const list = () => legacy.listBuckets().promise();
