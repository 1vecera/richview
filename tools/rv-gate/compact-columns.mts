// Node-only gate verification: decode the versioned chart columns with Node's zlib.
import { inflateSync } from "node:zlib";

type Grid = { min: number; max: number; steps: number };
export type Payload = { rows?: unknown[]; quant?: Record<string, Grid>; columns?: string[]; shown?: Record<string, unknown[]> };
type Compact = { version: number; bytes: number; data: string; shown?: string[] };

const MAX_BYTES = 128 * 1024 * 1024;
const MAX_ROWS = 1_000_000;
const MAX_COLUMNS = 128;
const MAX_CELLS = 8_000_000;

/** Expand the versioned columns for the existing precision and position checks. */
export function expandedColumns(payload: Payload & { compact?: Compact }): Payload {
	if (!payload || typeof payload !== "object" || Array.isArray(payload)) throw new Error("invalid chart payload");
	const encoded = payload.compact;
	if (encoded == null) return payload;
	if (encoded.version !== 1 || !Number.isSafeInteger(encoded.bytes) || encoded.bytes < 12 || encoded.bytes > MAX_BYTES ||
		typeof encoded.data !== "string" || encoded.data.length > Math.ceil((encoded.bytes + Math.floor(encoded.bytes / 1024) + 1024) / 3) * 4) throw new Error("invalid compact header");
	const compressed = Buffer.from(encoded.data, "base64");
	if (compressed.toString("base64") !== encoded.data) throw new Error("invalid compact base64");
	const inflated = inflateSync(compressed, { maxOutputLength: encoded.bytes, info: true }) as unknown as { buffer: Buffer; engine: { bytesWritten: number } };
	const raw = inflated.buffer;
	if (raw.length !== encoded.bytes || inflated.engine.bytesWritten !== compressed.length) throw new Error("invalid compact length");
	let at = 0;
	const take = (n: number) => {
		if (!Number.isSafeInteger(n) || n < 0 || n > raw.length - at) throw new Error("truncated compact column");
		const start = at;
		at += n;
		return raw.subarray(start, at);
	};
	const byte = () => take(1)[0];
	const u32 = () => take(4).readUInt32LE();
	if (take(4).toString("ascii") !== "RVC1") throw new Error("invalid compact magic");
	const rows = u32();
	const count = u32();
	if (rows > MAX_ROWS || count > MAX_COLUMNS || rows * count > MAX_CELLS) throw new Error("compact dimensions exceed bounds");
	const names = payload.columns ?? [];
	const shown = encoded.shown ?? [];
	if (!Array.isArray(names) || !Array.isArray(shown) || names.some((name) => typeof name !== "string") || shown.some((name) => typeof name !== "string") || count !== names.length + shown.length ||
		new Set(names).size !== names.length || new Set(shown).size !== shown.length ||
		shown.length !== Object.keys(payload.quant ?? {}).length || shown.some((name) => !names.includes(name) || !(name in (payload.quant ?? {})))) throw new Error("invalid compact columns");
	const columns: unknown[][] = [];
	const utf8 = new TextDecoder("utf-8", { fatal: true });
	for (let col = 0; col < count; col++) {
		const kind = byte();
		const values: unknown[] = [];
		if (kind === 0) {
			for (let i = 0; i < rows; i++) values.push(null);
		} else if (kind === 1) {
			if (rows > raw.length - at) throw new Error("truncated number column");
			for (let i = 0; i < rows; i++) {
				const tag = byte();
				if (tag === 0) values.push(null);
				else if (tag === 1) values.push(Number(take(8).readBigInt64LE()));
				else if (tag === 2) values.push(Number(take(8).readBigUInt64LE()));
				else if (tag === 3) {
					const number = take(8).readDoubleLE();
					if (!Number.isFinite(number)) throw new Error("invalid compact number");
					values.push(number);
				} else throw new Error("invalid number tag");
			}
		} else if (kind === 2) {
			const count = u32();
			if (count > rows || count > Math.floor((raw.length - at) / 4)) throw new Error("invalid dictionary length");
			const dictionary = [];
			for (let i = 0; i < count; i++) dictionary.push(utf8.decode(take(u32())));
			if (rows > Math.floor((raw.length - at) / 4)) throw new Error("truncated indices");
			for (let i = 0; i < rows; i++) {
				const id = u32();
				if (id > dictionary.length) throw new Error("invalid dictionary index");
				values.push(id === 0 ? null : dictionary[id - 1]);
			}
		} else if (kind === 3) {
			if (rows > raw.length - at) throw new Error("truncated boolean column");
			for (let i = 0; i < rows; i++) {
				const b = byte();
				if (b > 2) throw new Error("invalid boolean");
				values.push(b === 0 ? null : b === 2);
			}
		} else if (kind === 4) {
			const count = u32();
			if (count > rows || count > Math.floor((raw.length - at) / 4)) throw new Error("invalid dictionary length");
			const dictionary = [];
			for (let i = 0; i < count; i++) dictionary.push(utf8.decode(take(u32())));
			if (rows > raw.length - at) throw new Error("truncated mixed column");
			for (let i = 0; i < rows; i++) {
				const tag = byte();
				if (tag === 0) values.push(null);
				else if (tag === 1) values.push(Number(take(8).readBigInt64LE()));
				else if (tag === 2) values.push(Number(take(8).readBigUInt64LE()));
				else if (tag === 3) {
					const value = take(8).readDoubleLE();
					if (!Number.isFinite(value)) throw new Error("invalid compact number");
					values.push(value);
				} else if (tag === 4) {
					const id = u32();
					if (id >= dictionary.length) throw new Error("invalid dictionary index");
					values.push(dictionary[id]);
				} else if (tag === 5 || tag === 6) values.push(tag === 6);
				else throw new Error("invalid mixed cell tag");
			}
		} else throw new Error("invalid column type");
		columns.push(values);
	}
	if (at !== raw.length || (payload.rows !== undefined && !Array.isArray(payload.rows)) || (payload.rows?.length ?? 0) !== 0 ||
		(payload.shown !== undefined && (!payload.shown || typeof payload.shown !== "object" || Array.isArray(payload.shown))) || Object.keys(payload.shown ?? {}).length !== 0) throw new Error("unexpected compact data");
	const expandedRows = Array.from({ length: rows }, (_, i) => names.map((_, col) => columns[col][i]));
	const expandedShown = Object.fromEntries(shown.map((name, i) => [name, columns[names.length + i]]));
	const { compact: _compact, ...rest } = payload;
	return { ...rest, rows: expandedRows, shown: expandedShown };
}
