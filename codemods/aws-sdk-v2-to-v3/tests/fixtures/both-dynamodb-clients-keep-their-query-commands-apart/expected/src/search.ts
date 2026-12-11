import {
  DynamoDBClient,
  QueryCommand as DynamoDBQueryCommand,
} from "@aws-sdk/client-dynamodb";
import { DynamoDBDocumentClient, QueryCommand } from "@aws-sdk/lib-dynamodb";

const low = new DynamoDBClient();
const doc = DynamoDBDocumentClient.from(new DynamoDBClient(), {
  marshallOptions: { convertClassInstanceToMap: true, removeUndefinedValues: true },
});

export async function search(pk: string) {
  const raw = await low.send(new DynamoDBQueryCommand({ TableName: "t", KeyConditionExpression: "pk = :pk", ExpressionAttributeValues: { ":pk": { S: pk } } }));
  const items = await doc.send(new QueryCommand({ TableName: "t", KeyConditionExpression: "pk = :pk", ExpressionAttributeValues: { ":pk": pk } }));
  return { raw, items };
}
