const {
  CreateBucketCommand,
  DeleteObjectCommand,
  S3Client,
} = require("@aws-sdk/client-s3");

const s3 = new S3Client();

function remove(key, done) {
  s3.send(new DeleteObjectCommand({ Bucket: "files", Key: key }), (err, data) => {
    if (err && err.code === "NoSuchKey") return done(null);
    done(err, data);
  });
}

function create(bucket) {
  return new Promise((resolve, reject) => s3.send(new CreateBucketCommand({ Bucket: bucket }), (err) => (err ? reject(err) : resolve())));
}

module.exports = { remove, create };
