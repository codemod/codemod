'use strict';

var utils = require('./utils');

module.exports = function parse(a, b) {
    return utils.compact(utils.combine(a, b));
};
