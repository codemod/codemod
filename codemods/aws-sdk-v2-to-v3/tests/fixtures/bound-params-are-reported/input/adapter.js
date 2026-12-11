const AWS = require("aws-sdk");

class Adapter {
  constructor(bucket, overrides) {
    const options = { params: { Bucket: bucket }, region: "us-east-1" };
    Object.assign(options, overrides);
    this.s3 = new AWS.S3(options);
  }

  remove(Key) {
    return this.s3.deleteObject({ Key }).promise();
  }
}

module.exports = Adapter;
