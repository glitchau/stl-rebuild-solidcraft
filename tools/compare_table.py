"""A Markdown table of the plugin's check beside SolidCraft's own comparison (issue #431), from rebuild replies.

    python -I tools/compare_table.py REPLY.json [REPLY.json ...]     (golden/out/*/*.json, out/runs/*.json: others are passed over)

Areas are those beyond the tolerance, in mm2, the STL's and the rebuilt part's. "Differs" says where one of the
two finds nothing off and the other does.
"""
import glob
import json
import os
import sys


def rows(path):
    try:
        with open(path, encoding='utf-8') as f:
            reply = json.load(f)
    except (OSError, ValueError):
        return
    # A saved run is the list of its steps' replies, and a plugin's is under `result`.
    reply = reply[-1] if isinstance(reply, list) and reply else reply
    reply = reply.get('result') or reply if isinstance(reply, dict) else reply
    for r in (reply.get('trees') or [reply]) if isinstance(reply, dict) else []:
        check = r.get('check') if isinstance(r, dict) else None
        if isinstance(check, dict) and 'verdict' in check:
            yield r.get('body') or os.path.basename(path), r, check


def line(name, r, check):
    dev, num = check['deviation'], lambda v: '-' if v is None else f'{v:.3g}'
    ours = (check['beyond_area'] or {}).get('mm2'), (check['rebuilt_beyond_area'] or {}).get('mm2')
    fits = check['verdict'] == 'within tolerance' or check.get('confirmed') is True
    cells = [name, r.get('design') or r.get('mode') or '', check['verdict'].split()[0] + (', confirmed' if check.get('confirmed') else ''),
             ' / '.join(num(v) for v in ours), ' / '.join(num(dev[w]['max_mm']) for w in ('stl_to_rebuilt', 'rebuilt_to_stl')), str(len(r.get('gaps') or []))]
    c = check.get('compare') or {'error': 'not compared'}
    if 'error' in c:
        return cells + [c['error'], '', '', ''], False
    ways = c['stl_to_rebuilt'], c['rebuilt_to_stl']
    count = c.get('counted')
    regions = len(c['regions']) + (c['more_regions'] or 0)
    same = fits == (regions == 0 if count is None else count == 0)
    return cells + [' / '.join(num(w['beyond_mm2']) for w in ways), ' / '.join(num(w['max_mm']) for w in ways),
                    str(regions) + ('' if count is None else f', {count} counted'), '' if same else '**yes**'], not same


def main():
    paths = [p for a in sys.argv[1:] for p in (sorted(glob.glob(a)) or [a])]
    table = [line(*r) for p in paths for r in rows(p)]
    print('| Part | Design | Verdict | Check: beyond | Check: most, mm | Gaps | Compare: beyond | Compare: most, mm | Regions | Differs |')
    print('|' + ' --- |' * 10)
    for cells, _ in table:
        print('| ' + ' | '.join(cells) + ' |')
    print(f'\n{len(table)} parts, {sum(d for _, d in table)} differ')


if __name__ == '__main__':
    main()
