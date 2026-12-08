import type { Store, UserRepo } from "./repo";

// Parameters: the values never say what repo and store are, their types do.
// `repo`'s type is computed, so only the checker knows it is a UserRepo (a
// plain `UserRepo` annotation resolves without the checker).
export function register(repo: InstanceType<typeof UserRepo>, store: Store) {
  repo.save({ id: "é1" });
  store.put("users");
}

// A library member: no workspace function, but the checker knows where it
// is declared.
export function remember(list: string[]) {
  list.push("user");
}
