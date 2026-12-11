export function freeze<T>(obj: T, deep?: boolean): T
export function freeze(obj: any, deep: boolean = false): any {
	return deep ? Object.freeze(obj) : obj
}

export function plain(obj: any): any {
	return freeze(obj, true)
}
