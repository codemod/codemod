// Runs before the code of a session.

import "codemod-internal:nodes";
import "codemod-internal:console";
import { waker } from "codemod-internal:library";
import { wake } from "codemod-internal:later";

waker((call, worked, said) => wake([[call, worked, said]]));
