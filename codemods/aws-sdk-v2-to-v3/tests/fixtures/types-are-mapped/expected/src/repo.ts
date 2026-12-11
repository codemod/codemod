import AWS from "aws-sdk";
import {
  HeadObjectCommand,
  S3Client,
  type HeadObjectCommandInput,
  type HeadObjectCommandOutput,
} from "@aws-sdk/client-s3";
import {
  DynamoDBDocumentClient,
  GetCommand,
  type GetCommandInput,
} from "@aws-sdk/lib-dynamodb";

export class Repo {
  constructor(
    private readonly db: DynamoDBDocumentClient,
    private readonly s3: S3Client,
  ) {}

  async get(params: GetCommandInput): Promise<Record<string, any> | undefined> {
    const result = await this.db.send(new GetCommand(params));
    return result.Item;
  }

  async head(params: HeadObjectCommandInput): Promise<HeadObjectCommandOutput> {
    return this.s3.send(new HeadObjectCommand(params));
  }

  fail(error: AWS.AWSError) {
    return error.code;
  }
}
