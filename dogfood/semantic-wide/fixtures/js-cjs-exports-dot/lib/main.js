'use strict';
const u = require('./u');
function run(a) {
  u.isObj(a);
  u.last(a, 1);
  u.plain(a);
  return u.named(a);
}
module.exports = run;
