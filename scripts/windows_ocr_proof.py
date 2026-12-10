"""Assert real Windows OCR evidence: phrase, word boxes, languages, package identity.

Usage: windows_ocr_proof.py diag.json words.tsv [ind-exit-code]
A built binary or a skipped test is not evidence; this only passes on engine output.
"""
import json
import sys

PHRASE = 'The green library opens today'
diag = json.load(open(sys.argv[1], encoding='utf-8'))
w, h = diag['image']
assert diag['phrase_found'], 'engine did not return the phrase: ' + diag['text']
assert diag['engine_language'].lower().startswith('en'), diag['engine_language']
words = diag['words']
assert [x['text'].strip('.,') for x in words] == PHRASE.split(), [x['text'] for x in words]
xs = []
for x in words:
    x0, y0, x1, y1 = x['box']
    assert 0 <= x0 < x1 <= w and 0 <= y0 < y1 <= h, ('box outside image', x)
    assert (y1 - y0) * 3 > 0.05 * h, ('implausibly short box', x)
    xs.append(x0)
assert xs == sorted(xs) and len(set(xs)) == len(xs), ('words not left to right', xs)
assert diag['package_identity'].startswith('none'), diag['package_identity']

rows = [line.split('\t', 4) for line in open(sys.argv[2], encoding='utf-8').read().splitlines()]
assert [r[4] for r in rows] == [x['text'] for x in words], 'stream mode differs from diag mode'
for r, x in zip(rows, words):
    assert [int(v) for v in r[:4]] == x['box'], ('stream box differs', r, x)
print('PHRASE_OK', diag['text'])
print('LANGUAGES', diag['available_languages'], 'engine', diag['engine_language'])
print('BOXES', [(x['text'], x['box']) for x in words])
print('PACKAGE_IDENTITY', diag['package_identity'])
print('MAX_IMAGE_DIMENSION', diag['max_image_dimension'], 'RECOGNIZE_MS', diag['recognize_ms'])
if len(sys.argv) > 3:
    print('INDONESIAN_EXIT_CODE', sys.argv[3], '(0 = recognizer present, 3 = not installed)')
