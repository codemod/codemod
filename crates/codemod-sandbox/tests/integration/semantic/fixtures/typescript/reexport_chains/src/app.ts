import { thing, ns, nested } from "@/lib";
import * as lib from "@/lib/index";
import Default, { Widget } from "@/lib/widgets";
import { x as renamed } from "@/lib/impl";
import { dup } from "@/lib/both";
import { missing } from "@/lib/cycle_a";

const alias = renamed;

export function run() {
  thing();
  ns.x();
  nested.inner.y();
  lib.ns.y();
  Default();
  Widget();
  renamed();
  alias();
  dup();
  missing();
}
