'use strict'

const AWS = require('aws-sdk')

const dynamoDb = new AWS.DynamoDB.DocumentClient()

module.exports.get = async (event) => {
  const result = await dynamoDb.get({ TableName: process.env.TABLE, Key: { id: event.id } }).promise()
  await dynamoDb.update({
    TableName: process.env.TABLE,
    Key: { id: event.id },
    UpdateExpression: 'ADD tags :tags',
    ExpressionAttributeValues: { ':tags': dynamoDb.createSet(['seen']) },
  }).promise()
  const all = await dynamoDb.scan({ TableName: process.env.TABLE }).promise()
  return { item: result.Item, count: all.Count }
}
