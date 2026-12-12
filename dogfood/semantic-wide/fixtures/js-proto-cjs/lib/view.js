'use strict';
module.exports = View;

function View(name) {
  this.name = name;
  this.path = this.lookup(name);
}

View.prototype.lookup = function lookup(name) {
  return this.resolve('/', name);
};

View.prototype.resolve = function resolve(dir, file) {
  return dir + file;
};
