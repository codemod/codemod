'use strict'

const { DynamoDBClient } = require('@aws-sdk/client-dynamodb')
const {
  DynamoDBDocumentClient,
  GetCommand,
  ScanCommand,
  UpdateCommand,
} = require('@aws-sdk/lib-dynamodb')

const dynamoDb = DynamoDBDocumentClient.from(new DynamoDBClient(), {
  marshallOptions: { convertClassInstanceToMap: true, removeUndefinedValues: true },
})

module.exports.get = async (event) => {
  const result = await dynamoDb.send(new GetCommand({ TableName: process.env.TABLE, Key: { id: event.id } }))
  await dynamoDb.send(new UpdateCommand({
    TableName: process.env.TABLE,
    Key: { id: event.id },
    UpdateExpression: 'ADD tags :tags',
    ExpressionAttributeValues: { ':tags': new Set(['seen']) },
  }))
  const all = await dynamoDb.send(new ScanCommand({ TableName: process.env.TABLE }))
  return { item: result.Item, count: all.Count }
}
