declare module "codemod:files" {
  /** The workflow callback or JSSG transform's view of its target. */
  export interface Files {
    /** Read a UTF-8 file, including pending changes. Throws if the file is missing. */
    read(path: string): string;
    /** Whether a path names an existing file or directory. */
    exists(path: string): boolean;
    /**
     * Matching file paths, relative to the target, sorted by path. Files
     * `.gitignore` ignores are left out, as `forEachFile` leaves them out,
     * unless git tracks them;
     * `includeIgnored: true` lists them too (a gitignored `.env`), still
     * skipping `node_modules`, `.git` and build output folders unless the
     * glob names them. A file git tracks is listed in either case, unless
     * a folder on its path is now a symlink. A file created in this step
     * is listed as it will be once written.
     */
    list(glob: string, options?: { includeIgnored?: boolean }): string[];
    /**
     * Stage a new UTF-8 file. Throws if the path already exists.
     *
     * @deprecated Use `commitChanges([createFile(path, text)])`, with
     * `createFile` from `codemod/files` and `commitChanges` from
     * `codemod/workflow`: it is checked and kept with the step's other
     * changes. `files.create` keeps working in 2.x; `codemod workflow
     * upgrade` rewrites it.
     */
    create(path: string, text: string): void;
  }

  /** All paths must stay inside the target. */
  export const files: Readonly<Files>;

  /**
   * A whole-file change for `commitChanges()` from `codemod/workflow`.
   *
   * @experimental
   */
  export type FileChange =
    | { readonly op: "create"; readonly path: string; readonly text: string }
    | { readonly op: "move"; readonly from: string; readonly to: string }
    | { readonly op: "delete"; readonly path: string };

  /**
   * A new file, for `commitChanges()`. Paths are relative to the target. The
   * file must not exist, unless the same commit deletes it.
   *
   * @example
   * ```ts
   * import { commitChanges } from "codemod/workflow";
   * import { createFile } from "codemod/files";
   *
   * commitChanges([createFile("src/generated/index.ts", text)]);
   * ```
   *
   * @experimental
   */
  export function createFile(path: string, text: string): FileChange;

  /**
   * Move a file, for `commitChanges()`. Edits in the same commit, made on the
   * file at `from`, land at `to`.
   *
   * @experimental
   */
  export function moveFile(from: string, to: string): FileChange;

  /**
   * Delete a file, for `commitChanges()`. The same commit can't edit it.
   *
   * @experimental
   */
  export function deleteFile(path: string): FileChange;
}
