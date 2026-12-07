import { Repo, IRepo, Box, Other } from "./repo";

type R = Repo;

export class Client {
  send(msg: string) {
    return msg;
  }
}

export class Svc {
  client: Client;
  constructor(
    private repo: Repo,
    client: Client,
  ) {
    this.client = client;
  }
  get store(): Repo {
    return this.repo;
  }

  run() {
    this.repo.find("a");
    this.store.find("b");
  }
}

export function shapes(
  svc: Svc,
  maybe: Repo | null,
  alias: R,
  iface: IRepo,
  box: Box<Repo>,
  xs: Repo[],
  either: Repo | Other,
  loose: any,
) {
  svc.client.send("hi");
  maybe?.find("1");
  alias.find("2");
  iface.find("3");
  box.v.find("4");
  for (const r of xs) r.find("5");
  either.find("6");
  loose.find("7");
}
