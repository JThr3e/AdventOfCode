

def reverse(s):
    rev = ""
    for l in s:
        rev = l+rev
    return rev
        

def pass_gen(seed, start, passlen):
    idx = 0
    expanded = seed
    while len(expanded) < start+passlen:
        substr = expanded[idx:idx*2 + 1]
        expanded+=reverse(substr)
        idx += 1
    return expanded[start-1: start-1+passlen]

print(pass_gen("abcde", 60, 8))
    
    
#Seed: ndsmjrhf
#Password start: 1489
#Password length: 16    

print(pass_gen("ndsmjrhf", 1489, 16))
print(pass_gen("ndsmjrhf", 1489+100000000000000, 16))
