import DynamoDB from "aws-sdk/clients/dynamodb";

const dynamodb = new DynamoDB({ apiVersion: "2012-08-10" });

export async function find(id: string) {
  const { Item } = await dynamodb.getItem({ TableName: "items", Key: DynamoDB.Converter.marshall({ id }) }).promise();
  return Item ? DynamoDB.Converter.unmarshall(Item) : undefined;
}
