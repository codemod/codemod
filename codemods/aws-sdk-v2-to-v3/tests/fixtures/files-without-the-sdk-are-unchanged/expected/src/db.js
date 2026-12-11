const knex = require("knex")({ client: "pg" });

async function load(id) {
  const row = await knex("users").where({ id }).first();
  return cache.get(id).promise();
}

module.exports = { load };
