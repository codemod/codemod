import { DynamoDB } from "aws-sdk";

const low = new DynamoDB();
const doc = new DynamoDB.DocumentClient();

export async function search(pk: string) {
  const raw = await low.query({ TableName: "t", KeyConditionExpression: "pk = :pk", ExpressionAttributeValues: { ":pk": { S: pk } } }).promise();
  const items = await doc.query({ TableName: "t", KeyConditionExpression: "pk = :pk", ExpressionAttributeValues: { ":pk": pk } }).promise();
  return { raw, items };
}
