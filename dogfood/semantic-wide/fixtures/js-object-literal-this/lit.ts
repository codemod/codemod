const proto = {
  remove(field) {
    return field;
  },

  set(field) {
    this.remove(field);
    proto.remove(field);
  },
};
export default proto;
