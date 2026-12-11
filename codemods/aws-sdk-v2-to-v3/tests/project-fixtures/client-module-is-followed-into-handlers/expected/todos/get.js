const dynamodb = require("../dynamodb");
const { GetCommand } = require("@aws-sdk/lib-dynamodb");

module.exports.get = async (event) => {
  const Key = { id: event.pathParameters.id };
  const result = await dynamodb.send(new GetCommand({ TableName: process.env.TABLE, Key }));
  return { statusCode: 200, body: JSON.stringify(result.Item) };
};
