export class Repo {
  find(id: string) {
    return id;
  }
}

export class Svc {
  count = 0;
  private label: string;
  #secret = 1;
  static instances = 0;

  constructor(
    private repo: Repo,
    label: string,
  ) {
    this.label = label;
    repo.find("init");
    Svc.instances++;
  }

  get total() {
    return this.count + this.#secret;
  }
  set total(value: number) {
    this.count = value;
  }

  save() {
    this.count++;
    this.repo.find(this.label);
    return this.total;
  }

  onClick = () => {
    this.save();
    [1, 2].forEach((n) => {
      this.count += n;
    });
  };

  legacy() {
    const self = {
      count: 5,
      read() {
        return this.count;
      },
    };
    function detached(this: any) {
      return this.count;
    }
    return [self, detached];
  }
}
