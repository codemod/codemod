import Base from './base';

function create(): Str;
function create() {
  return new Str();
}
export { create };

export default class Str extends Base {
  min(n: number) {
    this.run(n);
    super.run(n);
    return this;
  }
}

export default interface Str extends Base {
  req(): Str;
}
