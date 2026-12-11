import AWS from "aws-sdk";
import { DocumentClient } from "aws-sdk/clients/dynamodb";

export class Repo {
  constructor(
    private readonly db: DocumentClient,
    private readonly s3: AWS.S3,
  ) {}

  async get(params: DocumentClient.GetItemInput): Promise<DocumentClient.AttributeMap | undefined> {
    const result = await this.db.get(params).promise();
    return result.Item;
  }

  async head(params: AWS.S3.HeadObjectRequest): Promise<AWS.S3.HeadObjectOutput> {
    return this.s3.headObject(params).promise();
  }

  fail(error: AWS.AWSError) {
    return error.code;
  }
}
