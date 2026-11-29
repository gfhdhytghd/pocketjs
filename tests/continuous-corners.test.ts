import { expect, test } from "bun:test";
import { encodePropValue } from "../framework/src/host.ts";
import { PROP, PROP_VALUE_KIND, VALUE_KIND, ANIMATABLE, encodeStyleTable, decodeStyleTable } from "../contracts/spec/spec.ts";

test("cornerCurve encodes explicitly and rejects invalid values", () => {
  expect(PROP.cornerCurve).toBe(84);
  expect(PROP_VALUE_KIND.cornerCurve).toBe(VALUE_KIND.int);
  expect(encodePropValue("cornerCurve", "circular")).toBe(0);
  expect(encodePropValue("cornerCurve", "continuous")).toBe(1);
  expect(encodePropValue("cornerCurve", 1)).toBe(1);
  expect(() => encodePropValue("cornerCurve", "apple")).toThrow();
  expect(() => encodePropValue("cornerCurve", 2)).toThrow();
  expect(ANIMATABLE as readonly string[]).not.toContain("cornerCurve");
});
test("cornerCurve style table survives base/focus/active binary roundtrip", () => {
  const records = [{base:[{prop:PROP.cornerCurve,value:1}],focus:[{prop:PROP.cornerCurve,value:0}],active:[{prop:PROP.cornerCurve,value:1}]}];
  expect(decodeStyleTable(encodeStyleTable(records)).styles).toEqual(records);
});
