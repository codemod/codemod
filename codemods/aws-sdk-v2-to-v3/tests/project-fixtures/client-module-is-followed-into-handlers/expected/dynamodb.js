const { DynamoDBClient } = require("@aws-sdk/client-dynamodb");
const { DynamoDBDocumentClient } = require("@aws-sdk/lib-dynamodb");

const client = DynamoDBDocumentClient.from(new DynamoDBClient(), {
  marshallOptions: { convertClassInstanceToMap: true, removeUndefinedValues: true },
});

module.exports = client;
