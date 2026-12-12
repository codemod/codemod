'use strict';

function make(x) {
	return make.helper(x);
}

make.helper = function helper(x) {
	return x + 1;
};

function twice(x) {
	return x * 2;
}

make.twice = twice;

module.exports = function run(v) {
	return make.twice(make(v));
};
