"""Check the public CLI contracts; optionally replay side-by-side against the former runner."""
import argparse
import copy
import json
import math
from pathlib import Path
import subprocess
import tempfile

CONFIG = {"Enabled": ["emo-private-chat", "emo-nav-guard"], "Invite": "fixture.example",
          "InstantKnife": True, "TeamSize": 3}


def trace():
    players = [dict(ID=1, Team="CT", Account="guest-a", Owner=True, Alive=True, Weapon="usp"),
               dict(ID=2, Team="T", Bot=True, Alive=True, Position=[80, 0, 0]),
               dict(ID=3, Team="CT", Bot=True, Alive=True),
               dict(ID=4, Team="T", Account="guest-b", Alive=True)]
    for p in players:
        p.update(Life=1, HP=100)
    events = []
    def event(kind, t=0, **kw):
        row = dict(Seq=len(events)+1, Time=t, Kind=kind, Round=1, Day="2026-12-01",
                   Players=copy.deepcopy(players))
        row.update(kw)
        events.append(row)
    def cmd(name, arg="", actor=1, t=0, **kw):
        event("command", t, Actor=actor, Command=name, Text=arg, **kw)

    event("map_start", Map="de_dust2", Spawns=[{"Position":[500,0,0],"Team":"CT"}])
    event("round_start")
    for p in players:
        event("connect", Actor=p["ID"])
        event("player_spawn", Actor=p["ID"])
    cmd("commands")
    cmd("discord")
    cmd("private", "ignored", actor=4)
    cmd("private", "local fixture")
    event("owner_reply", Actor=1, Text="ok")
    cmd("guns")
    cmd("guns", "weapon_aug")
    cmd("silencer")
    cmd("party")
    cmd("snapshot")
    cmd("titles", "usp-specialist")
    event("player_spawn", Actor=1)
    event("choose_spawn", Actor=1)
    players[0]["Protected"]=True
    event("before_damage", Actor=1)
    for kind in ["reload", "knife_deploy", "smoke_detonated"]:
        event(kind, Actor=1)
    event("before_collision", Actor=1, Entity="teammate_projectile")
    event("hostage_hurt", Actor=1, Entity="hostage")
    event("entity_dropped", Entity="ragdoll")
    event("pickup", Actor=3, Weapon="flashbang")
    event("bomb_pickup", Actor=2)
    event("nav_step", Actor=2, Text="blocked")
    event("bot_sight", Actor=2, Other=1, Visible=True)
    event("bot_sight", 0.3, Actor=2, Other=1, Visible=True)
    event("bot_sight", 0.4, Actor=2, Other=1)
    event("bot_sight", 2, Actor=2, Other=1)
    event("player_hurt", 2, Actor=2, Other=1, Damage=17)
    for _ in range(12):
        event("movement_sample", 2, Actor=4, Speed=500)
    event("bomb_planted", 2, Seconds=40, Position=[10, 20, 0])
    players[2]["Alive"]=False
    event("player_death", 2, Actor=3, Other=4)
    players[0]["Weapon"]="scout"
    event("tick", 8)
    players[2].update(Alive=True, Life=2)
    event("player_spawn", 8, Actor=3)
    event("tick", 16)
    players[0]["Weapon"]="usp"
    event("tick", 17)
    for _ in range(180):
        event("player_death", 18, Actor=2, Other=1, Weapon="usp")
    cmd("title", "usp-specialist", t=18)
    cmd("rank", t=18)
    event("bomb_begindefuse", 19, Actor=1)
    event("bomb_defused", 20, Actor=1)
    event("round_end", 20, Winner="CT")
    cmd("rtv", actor=1,t=31)
    cmd("rtv", actor=4,t=31)
    event("vote_failed", 31)
    event("tick", 70)
    event("disconnect", 70, Actor=4)
    event("map_start", Map="awp_test")
    event("round_start")
    players[0]["Alive"]=False
    cmd("takeover", Other=3)
    event("buy", Actor=1, Weapon="m4a1")
    event("player_spawn", Actor=3)
    event("map_start", Map="cs_bloodstrike_source")
    event("round_start")
    players[0]["Alive"]=True
    for _ in range(300):
        event("player_death", Actor=2, Other=1, Weapon="usp")
    event("roster_changed")
    cmd("rank")
    event("tick", Round=3)
    event("tick", Seq=1)
    players[2]["Life"]=0
    event("tick")
    return events


def same(a, b):
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(same(x,y) for x,y in zip(a,b))
    if type(a) in (int,float) and type(b) in (int,float):
        return math.isclose(a, b, abs_tol=1e-9, rel_tol=1e-12)
    return type(a) is type(b) and a == b


def replay(binary, events, root, name, initial=None, config=CONFIG):
    root=Path(root)
    cfg=root/(name+'.config')
    cfg.write_text(json.dumps(config))
    store=root/(name+'.profiles')
    if initial is not None:
        store.write_text(json.dumps(initial))
        store.chmod(0o600)
    text=''.join(json.dumps(e)+'\n' for e in events)
    raw=subprocess.check_output([binary,'run','-config',cfg,'-profiles',store],input=text,text=True)
    rows=[json.loads(line) for line in raw.splitlines()]
    assert len(rows)==len(events)
    assert store.stat().st_mode & 0o777 == 0o600
    return rows,json.loads(store.read_text())


def main(binary, reference):
    events=trace()
    catalog=lambda exe: json.loads(subprocess.check_output([exe,'catalog']))
    modules=catalog(binary)
    assert len(modules)==26
    with tempfile.TemporaryDirectory() as tmp:
        rows, profiles=replay(binary,events,tmp,'rust')
        assert [r['error'] for r in rows[-3:]]==['stale round','invalid sequence, time or event','stale life']
        assert all('error' not in r for r in rows[:-3])
        actions=[a for r in rows for a in r.get('actions',[])]
        assert {a['plugin'] for a in actions}=={m['ID'] for m in modules}
        assert {a['kind'] for a in actions} >= {'respawn','focus','look_at','release_focus','takeover',
            'c4_hud','round_hud','start_map_vote','end_match','set_title','set_suppressor','beacon'}
        assert [a['player'] for a in actions if a['kind']=='owner_inbox']==[1]
        assert abs(profiles['guest-a']['BotDelta'])<=15
        assert profiles['guest-a']['Title']=='usp-specialist'
        resumed=[dict(Seq=1,Kind="map_start",Map="de_dust2"),
                 dict(Seq=2,Kind="player_spawn",Actor=1,Players=events[0]['Players'])]
        fresh=dict(Seq=3,Kind='disconnect',Actor=1,Players=events[0]['Players'])
        restored, expired=replay(binary,resumed+[fresh],tmp,'expired',profiles,
                                 config={'Only':['emo-loadouts'],'SessionProfiles':True})
        assert restored[1]['actions'][0]['args']['primary']=='aug' and 'guest-a' not in expired
        if reference:
            assert catalog(reference)==modules
            old, old_profiles=replay(reference,events,tmp,'go')
            for i,(a,b) in enumerate(zip(rows,old)):
                assert same(a,b),(i,events[i]['Kind'],a,b)
            assert same(profiles, old_profiles), (profiles,old_profiles)
            a,_=replay(binary,resumed,tmp,'rust-import',old_profiles)
            b,_=replay(reference,resumed,tmp,'go-import',profiles)
            assert same(a,b)
    print(f'{len(modules)} modules, {len(events)} events, {len(actions)} actions; profiles and guards passed')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary')
    parser.add_argument('--reference')
    args=parser.parse_args()
    main(args.binary,args.reference)
