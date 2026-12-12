'use strict';

var combine = function combine(a, b) {
    return [].concat(a, b);
};

function compact(v) {
    return v;
}

module.exports = {
    combine: combine,
    compact: compact
};
