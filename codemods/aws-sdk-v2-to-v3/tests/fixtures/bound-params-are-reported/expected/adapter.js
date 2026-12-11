const { DeleteObjectCommand, S3Client } = require("@aws-sdk/client-s3");

class Adapter {
  constructor(bucket, overrides) {
    const options = { params: { Bucket: bucket }, region: "us-east-1" };
    Object.assign(options, overrides);
    this.s3 = new S3Client(options);
  }

  remove(Key) {
    return this.s3.send(new DeleteObjectCommand({ Key }));
  }
}

module.exports = Adapter;
