const AWS = require("aws-sdk");

const s3 = new AWS.S3();

function remove(key, done) {
  s3.deleteObject({ Bucket: "files", Key: key }, (err, data) => {
    if (err && err.code === "NoSuchKey") return done(null);
    done(err, data);
  });
}

function create(bucket) {
  return new Promise((resolve, reject) => s3.createBucket({ Bucket: bucket }, (err) => (err ? reject(err) : resolve())));
}

module.exports = { remove, create };
