'use strict';
module.exports = {
  remove(field) {
    return field;
  },

  set(field) {
    this.remove(field);
  },
};
