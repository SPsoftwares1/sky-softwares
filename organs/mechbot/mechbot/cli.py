from __future__ import annotations
import argparse,json,sys
from pathlib import Path
from . import Config,MechBot,parse_jrobol,compile_jrobol

def main(argv=None):
    p=argparse.ArgumentParser(prog="mechbot"); p.add_argument("--config"); p.add_argument("--data-dir",default="./mechbot-data")
    s=p.add_subparsers(dest="cmd",required=True); s.add_parser("inspect"); o=s.add_parser("observe"); o.add_argument("event_json")
    s.add_parser("plan"); c=s.add_parser("compile"); c.add_argument("manifest",type=Path); s.add_parser("verify-ledger")
    a=p.parse_args(argv)
    if a.cmd=="compile":
        try: out=compile_jrobol(parse_jrobol(a.manifest.read_text(encoding="utf-8")))
        except (OSError,ValueError) as e: print(f"mechbot: {e}",file=sys.stderr); return 2
        print(json.dumps(out,indent=2,sort_keys=True)); return 0
    cfg=Config.load(a.config) if a.config else Config(); bot=MechBot(cfg,a.data_dir)
    try:
        if a.cmd=="inspect": out={"designation":"MechBot Engineer","architecture":["orchestration","chassis","execution"],
            "guardian_module":{"level":bot.sentry.level,"active":bot.sentry.active},"supply_node":{"level":bot.dispenser.level,"active":bot.dispenser.active},
            "conduit_pair":{"level":bot.teleporter.level,"active":bot.teleporter.active},"digital_metal":bot.bank.balance,
            "physical_motion_enabled":cfg.physical_motion_enabled,"procurement_enabled":cfg.procurement_enabled,"ledger_valid":bot.ledger.verify()}
        elif a.cmd=="observe": out=bot.observe(json.loads(a.event_json))
        elif a.cmd=="plan": out=[bot.action_json(x) for x in bot.plan()]
        else: out={"valid":bot.ledger.verify()}
        print(json.dumps(out,indent=2,sort_keys=True)); return 0
    finally: bot.close()
if __name__=="__main__": raise SystemExit(main())
