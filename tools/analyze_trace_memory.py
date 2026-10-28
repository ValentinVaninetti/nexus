#!/usr/bin/env python3
import json
import sys

# Read trace memory and analyze learned programs
mem = json.load(open(sys.argv[1]))
print(f"crystals: {len(mem.get('crystals',[]))}")
print(f"programs: {len(mem.get('programs',[]))}")
for i,c in enumerate(mem.get('crystals',[])):
    print(f"  {i}: {c}")
