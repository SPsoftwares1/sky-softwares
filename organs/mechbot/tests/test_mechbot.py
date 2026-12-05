from __future__ import annotations
import hashlib,tempfile,unittest
from pathlib import Path
from mechbot import Action,ActionKind,Candidate,Config,FactoryQuote,MechBot,PartSpecification,SimulatedRover,compile_jrobol,pareto_frontier,parse_jrobol

class Factory:
    def request_quote(self,spec): return FactoryQuote("factory-1",spec["part_id"],90,12,.05,True,"quote-1")

class MechBotTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory(); self.root=Path(self.tmp.name)
        self.bot=MechBot(Config(allowed_transfer_roots=(str(self.root),)),self.root/"data")
    def tearDown(self): self.bot.close(); self.tmp.cleanup()
    def test_sentry_and_metal(self):
        self.assertEqual(self.bot.bank.balance,400)
        self.assertTrue(self.bot.observe({"sequence":1,"severity":"critical","message":"thermal throttle"})["alert"])
        self.assertEqual(self.bot.plan()[0].kind,ActionKind.MONITOR)
    def test_monotonic_events(self):
        self.bot.observe({"sequence":2,"message":"ok"})
        with self.assertRaises(ValueError): self.bot.observe({"sequence":2,"message":"replay"})
    def test_build_costs(self):
        actions=self.bot.plan(); self.assertEqual([x.target for x in actions],["dispenser","teleporter"])
        for action in actions: self.bot.execute(action)
        self.assertEqual(self.bot.bank.balance,175)
    def test_dispenser_cache(self):
        self.bot.execute(Action(ActionKind.BUILD,"dispenser",100,{"module_id":"dispenser_1"}))
        digest=self.bot.dispenser.put("cad",b"blueprint")
        self.assertEqual(digest,hashlib.sha256(b"blueprint").hexdigest())
    def test_teleporter_hash_and_path_policy(self):
        self.bot.execute(Action(ActionKind.BUILD,"teleporter",125,{"module_id":"teleporter_1"}))
        src,dst=self.root/"a",self.root/"b"; src.write_bytes(b"state")
        self.assertEqual(self.bot.teleporter.transfer(src,dst)["sha256"],hashlib.sha256(b"state").hexdigest())
        with self.assertRaises(PermissionError): self.bot.teleporter.transfer("/etc/hosts",dst)
    def test_physical_motion_disabled(self):
        rover=SimulatedRover(); a=Action(ActionKind.MOVE,"rover",parameters={"left":.2,"right":.2,"duration_ms":50})
        with self.assertRaises(PermissionError): self.bot.execute(a,approved=True)
        self.assertFalse(any(x["op"]=="drive" for x in rover.commands))
    def test_procurement_disabled_and_quote_only(self):
        spec=PartSpecification("hinge","robot hinge","aluminum",1,.1,100)
        with self.assertRaises(PermissionError): self.bot.request_factory_quotes(spec,approved=True)
        bot=MechBot(Config(procurement_enabled=True,allowed_transfer_roots=(str(self.root),)),self.root/"quote",suppliers=[Factory()])
        try:
            with self.assertRaises(PermissionError): bot.request_factory_quotes(spec)
            row=bot.request_factory_quotes(spec,approved=True)[0]
            self.assertTrue(row["eligible"]); self.assertFalse(row["order_placed"]); self.assertFalse(row["payment_sent"])
        finally: bot.close()
    def test_pareto(self):
        rows=[Candidate("cheap",1,20,.2),Candidate("fast",3,5,.2),Candidate("bad",5,30,.8)]
        self.assertEqual({x.name for x in pareto_frontier(rows)},{"cheap","fast"})
    def test_jrobol_compiles_plan_only(self):
        source='''LOAD_MODULE "nemoclaw.openshell_guardrails"\nLOAD_MODULE "waveshare.rover_drive"\nBUILD Galleon {\nCHASSIS: "Waveshare_Metal_4WD"\nSTORM Hybrid {\nSENTRY.Observe()\nWRENCH.Require_Operator_Approval()\n}\n}'''
        plan=compile_jrobol(parse_jrobol(source))
        self.assertEqual(plan["execution_mode"],"plan_only"); self.assertTrue(plan["requires_runtime_policy"])
    def test_jrobol_rejects_unknown_module(self):
        source='LOAD_MODULE "untrusted.exec"\nBUILD X {\nSTORM Y {\nRUN()\n}\n}'
        with self.assertRaises(ValueError): compile_jrobol(parse_jrobol(source))
    def test_ledger_integrity(self): self.assertTrue(self.bot.ledger.verify())

if __name__=="__main__": unittest.main()
