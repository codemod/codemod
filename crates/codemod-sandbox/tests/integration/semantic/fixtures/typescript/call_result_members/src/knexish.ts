// A tiny stand-in for a query builder factory (knex's shape): the default
// export is a function returning a builder instance.
class Builder {
  whereRaw(sql: string) {
    return this;
  }
}

export default function knex(table: string) {
  return new Builder();
}
