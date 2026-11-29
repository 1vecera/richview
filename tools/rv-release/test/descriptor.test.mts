// Host reason (ARC-03): tests of the release descriptor's schema: what a part replaces, the kept site baseline and the scans folder, with release 31's file still readable.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { parseDescriptor, partBase } from "../lib/descriptor.mts";
import { FIXTURE } from "./harness.mts";
import { FIXTURE_32 } from "./world.mts";

const raw = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const with32 = (change: (d: any) => void) => { const d = raw(FIXTURE_32); change(d); return d; }; // eslint-disable-line @typescript-eslint/no-explicit-any

test("release 31's descriptor is still readable and every part replaces what the release does", () => {
	const desc = parseDescriptor(raw(FIXTURE));
	for (const part of ["windows", "prod", "site", "hosted", "public"]) {
		const base = partBase(desc, part);
		assert.equal(base.old, desc.old, part);
		assert.equal(base.oldCandidate, desc.oldCandidate, part);
		assert.equal(base.previous, desc.previous, part);
	}
	assert.equal(desc.worker.keptAfterFailedCheck, undefined);
});

test("release 32's descriptor: hosted replaces candidate/32 and release 30, the other parts candidate/33 and release 31", () => {
	const desc = parseDescriptor(raw(FIXTURE_32));
	const hosted = partBase(desc, "hosted");
	assert.equal(hosted.oldCandidate, "candidate/32");
	assert.equal(hosted.old, "3d62257a3bf5983d82cec8f4649b501c9d9254c1");
	assert.equal(hosted.previous.release, "release-30");
	assert.equal(hosted.previous.updateSnapshot, "snap-09f5977bc25daba66");
	for (const part of ["windows", "prod", "site", "public"]) {
		const base = partBase(desc, part);
		assert.equal(base.oldCandidate, "candidate/33", part);
		assert.equal(base.previous.release, "release-31", part);
	}
	assert.equal(desc.worker.keptAfterFailedCheck?.ask, "richview-ai-keep-or-rollback-33");
	assert.equal(desc.publicBeforeScans, "release-30");
});

test("a part's own base is all or nothing and well formed", () => {
	assert.throws(() => parseDescriptor(with32((d) => { delete d.hosted.previous; })), /hosted carries its own old, oldCandidate and previous together \(it has old, oldCandidate\)/);
	assert.throws(() => parseDescriptor(with32((d) => { delete d.hosted.oldCandidate; })), /together \(it has old, previous\)/);
	assert.throws(() => parseDescriptor(with32((d) => { d.hosted.old = "3d62257a"; })), /hosted\.old must be a 40-hex commit/);
	assert.throws(() => parseDescriptor(with32((d) => { d.hosted.oldCandidate = "candidate/x"; })), /hosted\.oldCandidate must look like candidate\/32/);
	assert.throws(() => parseDescriptor(with32((d) => { d.hosted.previous.journal = "journal"; })), /hosted\.previous needs release and journal/);
	assert.throws(() => parseDescriptor(with32((d) => { delete d.hosted.previous.release; })), /hosted\.previous needs release and journal/);
	assert.doesNotThrow(() => parseDescriptor(with32((d) => { delete d.hosted.previous.retainedFull; delete d.hosted.previous.updateSnapshot; })));
});

test("a kept baseline names Daniel's answer by ask, option and exact label", () => {
	assert.throws(() => parseDescriptor(with32((d) => { delete d.worker.keptAfterFailedCheck.label; })), /keptAfterFailedCheck needs the ask, the option and the exact label/);
	assert.throws(() => parseDescriptor(with32((d) => { d.worker.keptAfterFailedCheck.label = "yes"; })), /exact label/);
	assert.throws(() => parseDescriptor(with32((d) => { d.worker.keptAfterFailedCheck.option = ""; })), /exact label/);
	assert.throws(() => parseDescriptor(with32((d) => { d.worker.keptAfterFailedCheck.ask = "Not A Name"; })), /exact label/);
	assert.doesNotThrow(() => parseDescriptor(with32((d) => { delete d.worker.keptAfterFailedCheck; })));
});

test("the folder holding Lenovo's wrapper is a release folder name, and release 32 names the last release that built there", () => {
	assert.equal(parseDescriptor(raw(FIXTURE_32)).pins.dockerRelease, "release-30");
	assert.equal(parseDescriptor(raw(FIXTURE)).pins.dockerRelease, undefined);
	assert.throws(() => parseDescriptor(with32((d) => { d.pins.dockerRelease = "../release-30"; })), /pins\.dockerRelease must name a release folder/);
});

test("the number of assets the previous release published is optional and a positive whole number", () => {
	assert.equal(parseDescriptor(raw(FIXTURE_32)).previousAssetCount, 8);
	assert.equal(parseDescriptor(raw(FIXTURE)).previousAssetCount, undefined);
	for (const bad of [0, -8, 8.5, "8"]) assert.throws(() => parseDescriptor(with32((d) => { d.previousAssetCount = bad; })), /previousAssetCount must be the whole number of assets/);
});

test("the scans folder is a release folder name", () => {
	assert.throws(() => parseDescriptor(with32((d) => { d.publicBeforeScans = "../release-30"; })), /publicBeforeScans must name a release folder/);
	assert.doesNotThrow(() => parseDescriptor(with32((d) => { delete d.publicBeforeScans; })));
});
