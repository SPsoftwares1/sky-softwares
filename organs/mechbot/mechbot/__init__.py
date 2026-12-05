"""MechBot Engineer: bounded digital robotics and guarded physical/M2M interfaces."""
from __future__ import annotations
import copy, hashlib, json, re, sqlite3, time
from collections import OrderedDict
from dataclasses import dataclass, field
from enum import StrEnum
from pathlib import Path
from typing import Any, Iterable, Protocol

class ActionKind(StrEnum):
    BUILD="build"; REPAIR="repair"; UPGRADE="upgrade"; MONITOR="monitor"
    CACHE="cache"; TRANSFER="transfer"; MOVE="move"; STOP="stop"

@dataclass(frozen=True, slots=True)
class Action:
    kind: ActionKind
    target: str
    cost: int = 0
    parameters: dict[str, Any] = field(default_factory=dict)

@dataclass(frozen=True, slots=True)
class Config:
    metal_capacity: int = 530
    threat_threshold: float = 0.7
    max_event_bytes: int = 65536
    max_transfer_bytes: int = 16777216
    cache_entries: int = 512
    allowed_transfer_roots: tuple[str,...] = ("./mechbot-data",)
    physical_motion_enabled: bool = False
    procurement_enabled: bool = False
    require_approval_for_physical: bool = True
    require_approval_for_procurement: bool = True
    def __post_init__(self):
        if self.metal_capacity < 130 or not 0 <= self.threat_threshold <= 1: raise ValueError("invalid capacity or threat threshold")
        if min(self.max_event_bytes,self.max_transfer_bytes,self.cache_entries) <= 0 or not self.allowed_transfer_roots: raise ValueError("invalid resource limits or transfer roots")
    @classmethod
    def load(cls,path):
        data=json.loads(Path(path).read_text(encoding="utf-8"))
        if not isinstance(data,dict) or set(data)-set(cls.__dataclass_fields__): raise ValueError("invalid chassis configuration")
        if "allowed_transfer_roots" in data: data["allowed_transfer_roots"]=tuple(data["allowed_transfer_roots"])
        return cls(**data)

class MetalBank:
    """Digital Metal is a bounded internal resource unit, not currency."""
    def __init__(self,capacity): self.capacity=capacity; self.balance=capacity; self.receipts=[]
    def reserve(self,operation,amount):
        if amount<0 or amount>self.balance: raise ValueError(f"insufficient Digital Metal for {operation}")
        self.balance-=amount; self.receipts.append((operation,-amount,self.balance))
    def recover(self,operation,amount):
        if amount<0: raise ValueError("negative recovery")
        self.balance=min(self.capacity,self.balance+amount); self.receipts.append((operation,amount,self.balance))

class DigitalSentry:
    """Guardian Module: deterministic event observer; it reports and never kills processes."""
    def __init__(self): self.level=1; self.active=True; self.events_seen=0; self.alerts=0
    def observe(self,event):
        if not self.active: return {"status":"inactive","alert":False}
        self.events_seen+=1; msg=str(event.get("message",""))[:2048]
        alert=str(event.get("severity","info")).lower() in {"critical","error"} or any(
            x in msg.lower() for x in ("critical","unauthorized","oom","thermal_throttle","integrity_failure"))
        alert |= self.level>=2 and bool(event.get("threshold_exceeded",False))
        alert |= self.level>=3 and bool(event.get("anomaly_detected",False))
        self.alerts+=int(alert)
        return {"status":"alert" if alert else "clear","alert":alert,"sequence":event.get("sequence"),
                "message_sha256":hashlib.sha256(msg.encode()).hexdigest()}
    def upgrade(self):
        if self.level>=3: raise ValueError("Guardian Module already level 3")
        self.level+=1

class DigitalDispenser:
    """Supply Node: bounded LRU cache and evidence-linked, non-executable skill metadata."""
    def __init__(self,capacity): self.level=1; self.active=False; self.capacity=capacity; self.cache=OrderedDict(); self.skills={}
    def put(self,key,payload):
        if not self.active: raise RuntimeError("Supply Node inactive")
        if not key or len(key)>512: raise ValueError("invalid cache key")
        digest=hashlib.sha256(payload).hexdigest(); self.cache[key]=bytes(payload); self.cache.move_to_end(key)
        while len(self.cache)>self.capacity: self.cache.popitem(last=False)
        return digest
    def get(self,key):
        value=self.cache.get(key)
        if value is not None: self.cache.move_to_end(key)
        return value
    def register_skill(self,name,description,evidence_sha256):
        if not name or not description or not re.fullmatch(r"[0-9a-f]{64}",evidence_sha256): raise ValueError("invalid skill evidence")
        ident=hashlib.sha256(f"{name}\0{description}\0{evidence_sha256}".encode()).hexdigest()[:16]
        self.skills[ident]={"name":name,"description":description,"evidence_sha256":evidence_sha256}; return ident
    def upgrade(self):
        if self.level>=3: raise ValueError("Supply Node already level 3")
        self.level+=1

class ConduitPair:
    """Teleporter: allowlisted, bounded, SHA-256-verified local file transfer."""
    def __init__(self,roots,max_bytes):
        self.level=1; self.active=False; self.max_bytes=max_bytes; self.transfers=0
        self.roots=tuple(Path(x).resolve() for x in roots)
    def checked(self,value):
        path=Path(value).resolve()
        if not any(path==root or root in path.parents for root in self.roots): raise PermissionError("path outside Teleporter roots")
        return path
    def transfer(self,source,destination):
        if not self.active: raise RuntimeError("Conduit Pair inactive")
        src,dst=self.checked(source),self.checked(destination)
        if not src.is_file() or src==dst: raise ValueError("invalid transfer endpoints")
        data=src.read_bytes()
        if len(data)>self.max_bytes: raise ValueError("transfer exceeds byte limit")
        digest=hashlib.sha256(data).hexdigest(); dst.parent.mkdir(parents=True,exist_ok=True)
        tmp=dst.with_name(dst.name+".mechbot-tmp")
        try:
            tmp.write_bytes(data)
            if hashlib.sha256(tmp.read_bytes()).hexdigest()!=digest: raise IOError("transfer integrity failure")
            tmp.replace(dst)
        finally: tmp.unlink(missing_ok=True)
        self.transfers+=1; return {"bytes":len(data),"sha256":digest,"destination":str(dst)}
    def upgrade(self):
        if self.level>=3: raise ValueError("Conduit Pair already level 3")
        self.level+=1

@dataclass(frozen=True, slots=True)
class Candidate:
    name:str; cost:float; latency_ms:float; risk:float

def pareto_frontier(candidates:Iterable[Candidate])->list[Candidate]:
    rows=list(candidates)
    if any(not x.name or min(x.cost,x.latency_ms,x.risk)<0 for x in rows): raise ValueError("invalid Pareto candidate")
    return [x for x in rows if not any(y is not x and y.cost<=x.cost and y.latency_ms<=x.latency_ms and y.risk<=x.risk
        and (y.cost<x.cost or y.latency_ms<x.latency_ms or y.risk<x.risk) for y in rows)]

@dataclass(frozen=True,slots=True)
class PartSpecification:
    part_id:str; description:str; material:str; quantity:int; tolerance_mm:float; maximum_budget:int
    def payload(self):
        if not self.part_id or not self.description or not self.material or self.quantity<=0 or self.tolerance_mm<=0 or self.maximum_budget<0: raise ValueError("invalid part specification")
        return {"schema":"mechbot.part-spec.v1","part_id":self.part_id,"description":self.description,"material":self.material,
                "quantity":self.quantity,"tolerance_mm":self.tolerance_mm,"maximum_budget":self.maximum_budget}
@dataclass(frozen=True,slots=True)
class FactoryQuote:
    supplier_id:str; part_id:str; total_price:int; lead_time_hours:float; tolerance_mm:float; capability_verified:bool; quote_id:str
class FactoryAgent(Protocol):
    def request_quote(self,specification:dict[str,Any])->FactoryQuote: ...
class ProcurementBroker:
    """M2M quote solicitation only; never places orders, signs contracts, or pays."""
    def __init__(self,suppliers=None): self.suppliers=tuple(suppliers or [])
    def solicit(self,spec):
        payload=spec.payload(); digest=hashlib.sha256(json.dumps(payload,sort_keys=True).encode()).hexdigest(); rows=[]
        for supplier in self.suppliers:
            q=supplier.request_quote(payload); rejects=[]
            if q.part_id!=spec.part_id: rejects.append("part_id_mismatch")
            if q.total_price>spec.maximum_budget: rejects.append("budget_exceeded")
            if q.tolerance_mm>spec.tolerance_mm: rejects.append("tolerance_not_met")
            if not q.capability_verified: rejects.append("supplier_capability_unverified")
            rows.append({"request_sha256":digest,"quote":{"supplier_id":q.supplier_id,"part_id":q.part_id,"total_price":q.total_price,
                "lead_time_hours":q.lead_time_hours,"tolerance_mm":q.tolerance_mm,"capability_verified":q.capability_verified,"quote_id":q.quote_id},
                "eligible":not rejects,"rejections":rejects,"requires_human_approval":True,"order_placed":False,"payment_sent":False})
        return sorted(rows,key=lambda x:(not x["eligible"],x["quote"]["total_price"],x["quote"]["lead_time_hours"]))

@dataclass(frozen=True,slots=True)
class RoverTelemetry:
    battery_voltage:float|None=None; motor_fault:bool=True; emergency_stop:bool=True; sensors:dict[str,Any]=field(default_factory=dict)
class RoverPort(Protocol):
    def telemetry(self)->RoverTelemetry: ...
    def stop(self)->None: ...
    def drive(self,left:float,right:float,duration_ms:int)->None: ...
class SimulatedRover:
    """Safe default: no motor commands are sent."""
    def __init__(self): self.commands=[]
    def telemetry(self): return RoverTelemetry(motor_fault=False,emergency_stop=True)
    def stop(self): self.commands.append({"op":"stop"})
    def drive(self,left,right,duration_ms): self.commands.append({"op":"drive","left":left,"right":right,"duration_ms":duration_ms})
class JsonLineSerialRover:
    """Optional ESP32 UART contract. Firmware must implement newline-delimited JSON."""
    def __init__(self,port,baudrate,motion_enabled=False):
        try: import serial
        except ImportError as exc: raise RuntimeError("install the serial extra") from exc
        if not port or baudrate<=0: raise ValueError("invalid UART configuration")
        self.serial=serial.Serial(port,baudrate=baudrate,timeout=1,write_timeout=1); self.motion_enabled=motion_enabled
    def exchange(self,cmd):
        self.serial.write((json.dumps(cmd)+"\n").encode()); line=self.serial.readline()
        if not line: raise TimeoutError("rover UART timeout")
        data=json.loads(line.decode())
        if not isinstance(data,dict): raise ValueError("rover response must be an object")
        return data
    def telemetry(self):
        x=self.exchange({"op":"telemetry"})
        return RoverTelemetry(x.get("battery_voltage"),bool(x.get("motor_fault",True)),bool(x.get("emergency_stop",True)),x.get("sensors",{}))
    def stop(self): self.exchange({"op":"stop"})
    def drive(self,left,right,duration_ms):
        if not self.motion_enabled: raise PermissionError("physical motion disabled")
        t=self.telemetry()
        if t.emergency_stop or t.motor_fault: raise PermissionError("rover interlock active")
        if not (-1<=left<=1 and -1<=right<=1 and 1<=duration_ms<=250): raise ValueError("wheel values or pulse duration out of bounds")
        self.exchange({"op":"drive","left":left,"right":right,"duration_ms":duration_ms})
    def close(self): self.serial.close()

class EvidenceLedger:
    def __init__(self,path):
        self.path=Path(path); self.path.parent.mkdir(parents=True,exist_ok=True); self.db=sqlite3.connect(self.path)
        self.db.execute("CREATE TABLE IF NOT EXISTS mechbot_events(id INTEGER PRIMARY KEY,at REAL,kind TEXT,payload TEXT,digest TEXT)"); self.db.commit()
    def append(self,kind,payload):
        encoded=json.dumps(payload,sort_keys=True,separators=(",",":")); digest=hashlib.sha256(f"{kind}\0{encoded}".encode()).hexdigest()
        self.db.execute("INSERT INTO mechbot_events(at,kind,payload,digest) VALUES(?,?,?,?)",(time.time(),kind,encoded,digest)); self.db.commit(); return digest
    def verify(self):
        rows=self.db.execute("SELECT kind,payload,digest FROM mechbot_events ORDER BY id").fetchall()
        return all(hashlib.sha256(f"{k}\0{p}".encode()).hexdigest()==d for k,p,d in rows)
    def close(self): self.db.close()

class MechBot:
    BUILD_COSTS={"sentry":130,"dispenser":100,"teleporter":125}
    def __init__(self,config=None,data_dir="./mechbot-data",rover=None,suppliers=None):
        self.config=config or Config(); self.data_dir=Path(data_dir).resolve(); self.data_dir.mkdir(parents=True,exist_ok=True)
        self.bank=MetalBank(self.config.metal_capacity); self.bank.reserve("initial-guardian-module",130)
        self.sentry=DigitalSentry(); self.dispenser=DigitalDispenser(self.config.cache_entries)
        self.teleporter=ConduitPair(self.config.allowed_transfer_roots,self.config.max_transfer_bytes)
        self.rover=rover or SimulatedRover(); self.procurement=ProcurementBroker(suppliers)
        self.state={"metal":self.bank.balance,"threat_level":0.0,"last_sequence":0,
                    "modules":{"sentry_1":{"kind":"sentry","level":1,"active":True}}}
        self.latest_alert=False; self.anchors={}; self.ledger=EvidenceLedger(self.data_dir/"mechbot.sqlite3")
        self.ledger.append("mechbot.initialized",{"metal":self.bank.balance,"mode":"simulation" if isinstance(self.rover,SimulatedRover) else "hardware"})
    def observe(self,event):
        if len(json.dumps(event).encode())>self.config.max_event_bytes: raise ValueError("event exceeds byte limit")
        seq=int(event.get("sequence",self.state["last_sequence"]+1))
        if seq<=self.state["last_sequence"]: raise ValueError("event sequence must increase")
        event={**event,"sequence":seq}; result=self.sentry.observe(event); self.state["last_sequence"]=seq
        self.latest_alert=bool(result["alert"]); self.state["threat_level"]=1.0 if self.latest_alert else min(.69,self.state["threat_level"]*.5)
        self.ledger.append("sentry.observation",{"event":event,"result":result}); return result
    def plan(self):
        if self.latest_alert or self.state["threat_level"]>=self.config.threat_threshold: actions=[Action(ActionKind.MONITOR,"sentry_1")]
        else:
            actions=[Action(ActionKind.BUILD,n,c,{"module_id":f"{n}_1"}) for n,c in self.BUILD_COSTS.items()
                if n!="sentry" and f"{n}_1" not in self.state["modules"] and self.bank.balance>=c]
            if not actions: actions=[Action(ActionKind.MONITOR,"all")]
        self.ledger.append("engineer.plan",{"actions":[self.action_json(a) for a in actions],"metal":self.bank.balance}); return actions
    @staticmethod
    def action_json(a): return {"kind":a.kind.value,"target":a.target,"cost":a.cost,"parameters":a.parameters}
    def execute(self,a,approved=False):
        if a.kind==ActionKind.BUILD:
            self.bank.reserve(f"build:{a.target}",a.cost)
            if a.target=="dispenser": self.dispenser.active=True; level=self.dispenser.level
            elif a.target=="teleporter": self.teleporter.active=True; level=self.teleporter.level
            elif a.target=="sentry": self.sentry.active=True; level=self.sentry.level
            else: self.bank.recover("failed-build-refund",a.cost); raise ValueError("unknown digital robot")
            ident=a.parameters.get("module_id",f"{a.target}_1"); self.state["modules"][ident]={"kind":a.target,"level":level,"active":True}
            result={"status":"built","module_id":ident,"level":level}
        elif a.kind==ActionKind.UPGRADE:
            if a.target not in self.state["modules"]: raise KeyError(a.target)
            self.bank.reserve(f"upgrade:{a.target}",a.cost); kind=self.state["modules"][a.target]["kind"]
            robot={"sentry":self.sentry,"dispenser":self.dispenser,"teleporter":self.teleporter}[kind]
            try: robot.upgrade()
            except Exception: self.bank.recover("failed-upgrade-refund",a.cost); raise
            self.state["modules"][a.target]["level"]=robot.level; result={"status":"upgraded","level":robot.level}
        elif a.kind==ActionKind.MONITOR: result={"status":"monitoring","events_seen":self.sentry.events_seen,"alerts":self.sentry.alerts}
        elif a.kind==ActionKind.REPAIR:
            self.sentry.active=self.dispenser.active=self.teleporter.active=True; result={"status":"repaired"}
        elif a.kind==ActionKind.CACHE:
            data=a.parameters["payload"]; data=data.encode() if isinstance(data,str) else data
            result={"status":"cached","sha256":self.dispenser.put(a.target,data)}
        elif a.kind==ActionKind.TRANSFER: result={"status":"transferred",**self.teleporter.transfer(a.parameters["source"],a.parameters["destination"])}
        elif a.kind==ActionKind.STOP: self.rover.stop(); result={"status":"stopped"}
        elif a.kind==ActionKind.MOVE:
            if not self.config.physical_motion_enabled or (self.config.require_approval_for_physical and not approved): raise PermissionError("physical motion disabled or approval missing")
            left,right=float(a.parameters["left"]),float(a.parameters["right"]); duration=int(a.parameters["duration_ms"])
            if not (-1<=left<=1 and -1<=right<=1 and 1<=duration<=250): raise ValueError("motion bounds exceeded")
            self.rover.drive(left,right,duration); result={"status":"command_sent"}
        else: raise ValueError(f"unsupported action {a.kind}")
        self.state["metal"]=self.bank.balance; self.ledger.append("runtime.action",{"action":self.action_json(a),"result":result}); return result
    def blink_anchor(self,name):
        if not name: raise ValueError("anchor name required")
        self.anchors[name]=copy.deepcopy(self.state); return self.ledger.append("blink.anchor",{"name":name,"state":self.state})
    def blink_restore(self,name):
        if name not in self.anchors: raise KeyError(name)
        self.state=copy.deepcopy(self.anchors[name]); self.bank=MetalBank(self.config.metal_capacity)
        self.bank.reserve("restore-anchor",self.config.metal_capacity-self.state["metal"])
        self.ledger.append("blink.restore",{"name":name,"state":self.state})
    def request_factory_quotes(self,spec,approved=False):
        if not self.config.procurement_enabled: raise PermissionError("M2M procurement disabled")
        if self.config.require_approval_for_procurement and not approved: raise PermissionError("operator approval required")
        rows=self.procurement.solicit(spec); self.ledger.append("procurement.quotes",{"part_id":spec.part_id,"quotes":rows}); return rows
    def close(self): self.rover.stop(); self.ledger.close()

class JRobolError(ValueError): pass
@dataclass(frozen=True,slots=True)
class Manifest:
    name:str; modules:tuple[str,...]; properties:dict[str,str]; storm_name:str; directives:tuple[str,...]
def _block(pattern,source,label):
    match=re.search(pattern,source)
    if not match: raise JRobolError(f"expected {label} block")
    opening=source.find("{",match.start()); depth=0
    for i in range(opening,len(source)):
        if source[i]=="{": depth+=1
        elif source[i]=="}":
            depth-=1
            if depth==0: return match.group(1),source[opening+1:i]
    raise JRobolError(f"unterminated {label} block")
def parse_jrobol(source):
    if len(source.encode())>65536: raise JRobolError("manifest exceeds byte limit")
    modules=tuple(re.findall(r'^\s*LOAD_MODULE\s+"([A-Za-z0-9_.-]+)"\s*$',source,re.M))
    if not modules: raise JRobolError("LOAD_MODULE required")
    name,body=_block(r'\bBUILD\s+([A-Za-z_]\w*)\s*\{',source,"BUILD")
    props=dict(re.findall(r'^\s*([A-Z_]+)\s*:\s*"?([^"\n]+?)"?\s*$',body,re.M))
    storm,inner=_block(r'\bSTORM\s+([A-Za-z_]\w*)\s*\{',body,"STORM")
    directives=tuple(x.strip() for x in inner.splitlines() if x.strip() and not x.strip().startswith("//"))
    return Manifest(name,modules,props,storm,directives)
def compile_jrobol(manifest):
    allowed={"nemoclaw.openshell_guardrails","nemoclaw.openshell","waveshare.rover_drive","mechbot.digital_sentry","mechbot.supply_node","mechbot.conduit_pair","mechbot.m2m_routing"}
    unknown=sorted(set(manifest.modules)-allowed)
    if unknown: raise JRobolError(f"unregistered modules: {unknown}")
    return {"schema":"mechbot.jrobol-plan.v1","build":manifest.name,"modules":list(manifest.modules),
        "properties":manifest.properties,"storm":{"name":manifest.storm_name,"directives":list(manifest.directives)},
        "execution_mode":"plan_only","requires_runtime_policy":True}
