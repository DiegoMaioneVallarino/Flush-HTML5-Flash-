import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {referencePixels,referencePath,encodePng,decodePng,compare,fixture} from './render-reference.mjs';
test('A01 PNG matches independent opaque reference pixel for pixel',()=>{const actual=decodePng(readFileSync(referencePath));assert.deepEqual(compare(actual,referencePixels()),{mismatches:0,first:-1});assert.equal(actual.width,960);assert.equal(actual.height,540);});
test('PNG codec round trip preserves every pixel',()=>{const expected=referencePixels(100,10,true);assert.deepEqual(decodePng(encodePng(expected)),expected);});
test('static time invariance, animated period, full 10k workload',()=>{assert.deepEqual(referencePixels(100,0),referencePixels(100,239));assert.deepEqual(referencePixels(100,0,true),referencePixels(100,240,true));assert.notDeepEqual(referencePixels(100,0,true),referencePixels(100,10,true));assert.equal(referencePixels(10000,239,true).pixels.length,fixture.width*fixture.height*4);});
test('detect pixel mismatch and refuse corrupt PNG',()=>{const expected=referencePixels(100);const actual={...expected,pixels:Buffer.from(expected.pixels)};actual.pixels[0]^=1;assert.deepEqual(compare(actual,expected),{mismatches:1,first:0});const b=encodePng(expected);const corrupt=Buffer.from(b);corrupt[30]^=1;assert.throws(()=>decodePng(corrupt),/CRC/);assert.throws(()=>decodePng(b.subarray(0,b.length-12)),/Incomplete/);});
test('known origin rectangle and palette, opaque target',()=>{const {pixels}=referencePixels(100);assert.deepEqual([...pixels.subarray(0,4)],[255,227,90,255]);for(let i=3;i<pixels.length;i+=4)assert.equal(pixels[i],255);assert.throws(()=>referencePixels(7),/Invalid/);});
