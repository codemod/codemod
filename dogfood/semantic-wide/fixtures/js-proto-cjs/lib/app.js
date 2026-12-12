'use strict';
var View = require('./view');
var compile = require('./utils').compile;

var app = exports = module.exports = {};

app.init = function init() {
  this.setup();
};

app.setup = function setup() {
  return compile(1);
};

function render() {
  var v = new View('a');
  v.lookup('b');
  app.setup();
}

render();
