// Shaped like mongoose: the JavaScript has no save, its declarations do.
export declare class Model {
  constructor(doc: object);
  save(): Promise<this>;
}
