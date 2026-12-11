const AWS = require("aws-sdk");
const { S3Client } = require("@aws-sdk/client-s3");

AWS.config.update({ region: "eu-west-1" });

const s3 = new S3Client();
const sqs = new AWS.SQS();

async function run() {
  await s3.waitFor("objectExists", { Bucket: "files", Key: "a" }).promise();
  const stream = s3.getObject({ Bucket: "files", Key: "a" }).createReadStream();
  const request = s3.putObject({ Bucket: "files", Key: "b", Body: "x" });
  request.on("httpUploadProgress", console.log);
  await request.promise();
  await sqs.sendMessage({ QueueUrl: "q", MessageBody: "m" }).promise();
  return stream;
}

module.exports = { run };
