


def resolve_trace(circuit, x, y):
    if circuit[x][y] != '.':
        return circuit[x][y], False
    # some of the logic here is probably unecessarry but im too lazy to simplify it (i.e. the distinction between Y and . is probably not necessarry)
    top = '#' if (x-1 < 0 or circuit[x-1][y] == '#') else ('Y' if circuit[x-1][y] == "-" or circuit[x-1][y] == "L" or circuit[x-1][y] == "F" else ('.' if circuit[x-1][y] == '.' else '#'))
    bottom = '#' if (x+1 >= len(circuit) or circuit[x+1][y] == '#') else ('Y' if circuit[x+1][y] == "-" or circuit[x+1][y] == "7" or circuit[x+1][y] == "J" else ('.' if circuit[x+1][y] == '.' else '#'))
    right = '#' if (y+1 >= len(circuit) or circuit[x][y+1] == '#') else ('Y' if circuit[x][y+1] == "|" or circuit[x][y+1] == "7" or circuit[x][y+1] == "F" else ('.' if circuit[x][y+1] == '.' else '#'))
    left = '#' if (y-1 < 0 or circuit[x][y-1] == '#') else ('Y' if circuit[x][y-1] == "|" or circuit[x][y-1] == "L" or circuit[x][y-1] == "J" else ('.' if circuit[x][y-1] == '.' else '#'))
    print((left, right, top, bottom))
    traces = [left, right, top, bottom]
    #if there are two and only two inbound traces we can resolve the trace
    if traces.count('#') == 2:
        match (left, right, top, bottom):
            case ('#','#',_,_): return "|", True
            case (_,_,"#","#"): return "-", True
            case (_,"#","#",_): return "7", True
            case ("#",_,"#",_): return "F", True
            case (_,"#",_,"#"): return "J", True
            case ("#",_,_,"#"): return "L", True
    return circuit[x][y], False
    
    
def print_circ(circuit):
    for i in range(0, len(circuit)):
        print()
        for j in range(0, len(circuit)):
            print(circuit[i][j], end="")
    print()
    print()

     
circuit = []

with open("test.txt") as f:
    txt = f.read()
    for i,line in enumerate(txt.splitlines()):
        circuit.append([])
        for pos in line:
            circuit[i].append(pos)


print_circ(circuit)
print(resolve_trace(circuit, 0, 0))

circuit[0][0], _ = resolve_trace(circuit, 0, 0)
print_circ(circuit)
circuit[1][0], _ = resolve_trace(circuit, 1, 0)
print_circ(circuit)

#changed = True
#while changed:
#    changed = False
#    for i in range(0, len(circuit)):
#        for j in range(0, len(circuit)):
#            update, change = resolve_trace(circuit, i, j)
#            circuit[i][j] = update
#            changed |= change
#
#print_circ(circuit)
