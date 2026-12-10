// Shaped like knex: a function whose return type is callable, and the call
// gives a builder whose methods return `this`.
export interface QueryBuilder {
  whereRaw(sql: string): this;
}

export interface Knex {
  (table: string): QueryBuilder;
}

declare const client: Knex;

export default function connect(config: object): Knex {
  return client;
}
