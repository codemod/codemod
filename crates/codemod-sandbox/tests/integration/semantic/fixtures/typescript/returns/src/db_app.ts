import knex from "fakeknex";
import connect from "./db";
import { Model } from "./models";
import { make, makeAny } from "./repo";

// Members of what a call returns, known only from declarations: a package's
// .d.ts (knex), a workspace interface (connect), a declare class (Model).
export function queries(sql: string, doc: object) {
  knex({})("users").whereRaw(sql);
  const db = knex({});
  db("users").whereRaw(sql).whereRaw(sql);
  connect({})("users").whereRaw(sql);
  new Model(doc).save();
  make().save();
  makeAny().save();
}

export function remember(list: string[]) {
  list.push("user");
}
