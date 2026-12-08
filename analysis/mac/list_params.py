import pedalboard, sys, json, time
t=time.time()
p = pedalboard.load_plugin("/Library/Audio/Plug-Ins/VST3/Prophet-5 V.vst3")
print("loaded", time.time()-t, p.is_instrument, file=sys.stderr)
out=[]
for k,v in p.parameters.items():
    d=dict(key=k, name=v.name, value=str(v.raw_value), label=v.label, units=v.units if hasattr(v,'units') else '', num_steps=v.num_steps, is_discrete=v.is_discrete)
    try:
        d['string']=str(v.string_value)
    except Exception as e: pass
    try:
        d['range']=[str(v.min_value),str(v.max_value),str(v.step_size)]
    except Exception as e: d['range']=str(e)
    try:
        d['valid']=list(map(str,v.valid_values))[:40] if v.is_discrete or v.num_steps<50 else None
    except Exception as e: pass
    out.append(d)
json.dump(out, open("params_raw.json","w"), indent=1)
print(len(out))
for d in out: print(d['key'], '|', d['name'], '|', d['value'], '|', d.get('string'), '|', d['range'], d['num_steps'])