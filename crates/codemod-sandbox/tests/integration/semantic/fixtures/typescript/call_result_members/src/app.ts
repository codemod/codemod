import knex from "./knexish";

function store() {
  return {
    get(key: string) {
      return key;
    },
    put: (key: string) => key,
  };
}

function curry(a: number) {
  return function add(b: number) {
    return a + b;
  };
}

class Model {
  constructor(data: object) {}
  save() {
    return 1;
  }
}

function opaque(x: any) {
  return x.client;
}

export function run(sql: string, ext: any) {
  store().get("a");
  store().put("b");
  curry(1)(2);
  new Model({}).save();
  knex("t").whereRaw(sql);
  const q = knex("u");
  q.whereRaw(sql);
  opaque(ext).query();
}
