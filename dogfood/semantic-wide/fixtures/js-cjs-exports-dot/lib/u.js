'use strict';
exports.isObj = v => v !== null && typeof v === 'object';
exports.last = (s, i) => {
  if (i > 0) return exports.last(s, i - 1);
  return exports.isObj(s);
};
function named(x) { return x; }
exports.named = named;
module.exports.plain = function plain(y) { return module.exports.plain(y); };
