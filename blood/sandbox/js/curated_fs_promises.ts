import { promises } from "codemod-internal:curated-fs";

export const { readFile, writeFile, readdir, mkdir, stat, unlink } = promises;
export default promises;
