'use strict';

function setup(env) {
	createDebug.coerce = coerce;
	createDebug.env = env;

	function createDebug(namespace) {
		return createDebug.coerce(namespace);
	}

	function coerce(val) {
		return String(val);
	}

	return createDebug;
}

module.exports = setup;
