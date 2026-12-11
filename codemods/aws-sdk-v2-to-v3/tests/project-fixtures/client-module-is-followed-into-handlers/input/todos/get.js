const dynamodb = require("../dynamodb");

module.exports.get = async (event) => {
  const Key = { id: event.pathParameters.id };
  const result = await dynamodb.get({ TableName: process.env.TABLE, Key }).promise();
  return { statusCode: 200, body: JSON.stringify(result.Item) };
};
