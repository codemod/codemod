import { Repo, RepoBox, Raw, loadRepo, either } from "./repo";

export class Svc {
  constructor(private repo: Repo) {}
  getRepo(): Repo {
    return this.repo;
  }

  async run(rb: RepoBox, raw: Raw, ro: Readonly<Repo>, picked: Pick<Repo, "find">) {
    rb.v.find("extends");
    ro.find("readonly");
    picked.find("pick");
    this.getRepo().find("method");
    (await loadRepo()).find("await");
    Repo.create().find("static");
    raw.v.find("raw");
    either(true).find("either");
  }
}
