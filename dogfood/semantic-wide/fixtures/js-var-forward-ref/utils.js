'use strict';

var mergeOnce = function mergeOnce(target, source) {
    return merge(target, source);
};

var merge = function merge(target, source) {
    if (!source) {
        return target;
    }
    return Object.assign({}, target, source);
};

function later(a) {
    return merge(a, {});
}

module.exports = { merge: merge, mergeOnce: mergeOnce, later: later };
