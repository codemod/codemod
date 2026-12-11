process.env.DEBUG = "app";
const debug = require("debug");

module.exports = debug("app");
