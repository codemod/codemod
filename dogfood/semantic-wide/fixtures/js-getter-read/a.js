export class Box {
	#w = 2;
	get #cols() {
		return this.#w;
	}
	get size() {
		return this.#w * 2;
	}
	area() {
		return this.#cols * this.size;
	}
}

export function use(b) {
	const box = new Box();
	return box.size + box.area();
}
