export function run(recipe: (x: number) => number, base: number) {
	let result
	if (base > 0) {
		try {
			result = recipe(base)
		} finally {
			console.log("done")
		}
		return result
	}
	let other
	if (base < 0) {
		other = recipe(-base)
	}
	return other
}
