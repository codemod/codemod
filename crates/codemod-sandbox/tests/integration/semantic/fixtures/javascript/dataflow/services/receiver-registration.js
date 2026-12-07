import * as handlers from "../receivers.js";

export function install() {
  this.add("work", handlers.selected);
  this.park(handlers.parked);
}

const other = { add(name, handler) {} };
other.add("work", handlers.ignored);
