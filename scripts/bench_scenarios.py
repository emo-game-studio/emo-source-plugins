"""Measure the real Linux plugin runner. The host, players and clock are simulated."""
import argparse
import json
import math
from pathlib import Path
import statistics
import subprocess
import tempfile
import time

PLUGINS = {'equip': 'emo-loadouts', 'hud': 'emo-hud', 'vote': 'emo-rock-the-vote'}


def replay(binary, scenario, size, samples, selection):
    players = [dict(ID=i+1, Life=1, Team='CT', Alive=True, Bot=(i % 4 != 0),
                    Account='' if i % 4 else f'fixture-{i}') for i in range(size)]
    with tempfile.TemporaryDirectory() as tmp:
        config = Path(tmp, 'config.json')
        config.write_text(json.dumps({'Only': selection}))
        with subprocess.Popen([binary, 'run', '-config', config], text=True,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as runner:
            seq = 0
            def send(kind, timestamp, **fields):
                nonlocal seq
                seq += 1
                data = dict(Seq=seq, Kind=kind, Time=timestamp, Players=players, **fields)
                start = time.perf_counter_ns()
                runner.stdin.write(json.dumps(data, separators=(',', ':')) + '\n')
                runner.stdin.flush()
                reply = json.loads(runner.stdout.readline())
                elapsed = (time.perf_counter_ns() - start) / 1000
                assert reply['seq'] == seq and 'error' not in reply, reply
                return [a['kind'] for a in reply['actions']], elapsed

            timings = []
            for i in range(samples + 30):
                send('map_start', 0, Map='de_dust2')
                send('round_start', 1, Round=1)
                if scenario == 'equip':
                    actions, duration = send('player_spawn', 2, Actor=1)
                    assert 'equip' in actions
                elif scenario == 'hud':
                    send('bomb_planted', 2, Seconds=40)
                    actions, duration = send('tick', 3)
                    assert 'c4_hud' in actions
                    assert 'c4_hud' not in send('tick', 3.1)[0]
                else:
                    eligible = [p['ID'] for p in players if not p['Bot']]
                    needed = math.ceil(len(eligible) * .6)
                    for actor in eligible[:needed-1]:
                        assert 'start_map_vote' not in send('command', 31, Actor=actor, Command='rtv')[0]
                    actions, duration = send('command', 31, Actor=eligible[needed-1], Command='rtv')
                    assert 'start_map_vote' in actions
                if i >= 30:
                    timings.append(duration)
            status = Path(f'/proc/{runner.pid}/status').read_text().splitlines()
            high = next(int(line.split()[1]) for line in status if line.startswith('VmHWM:'))
            runner.stdin.close()
            assert runner.wait(timeout=5) == 0
    return round(statistics.median(timings), 1), round(sorted(timings)[math.ceil(.95*samples)-1], 1), high


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary')
    parser.add_argument('--samples', type=int, default=300)
    parser.add_argument('--sizes', nargs='+', type=int, default=[5, 32])
    args = parser.parse_args()
    if args.samples <= 0:
        parser.error('samples must be positive')
    if any(not 1 <= size <= 64 for size in args.sizes):
        parser.error('roster sizes must be in 1..64')
    print('scenario roster config p50_us p95_us peak_RSS_KiB', flush=True)
    for scenario, plugin in PLUGINS.items():
        for size in args.sizes:
            for name, enabled in [('single', [plugin]), ('three', list(PLUGINS.values()))]:
                print(scenario, size, name, *replay(args.binary, scenario, size, args.samples, enabled), flush=True)
