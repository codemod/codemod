import { DynamoDBClient, GetItemCommand } from "@aws-sdk/client-dynamodb";
import { marshall, unmarshall } from "@aws-sdk/util-dynamodb";

const dynamodb = new DynamoDBClient();

export async function find(id: string) {
  const { Item } = await dynamodb.send(new GetItemCommand({ TableName: "items", Key: marshall({ id }, { convertClassInstanceToMap: true, removeUndefinedValues: true }) }));
  return Item ? unmarshall(Item) : undefined;
}
