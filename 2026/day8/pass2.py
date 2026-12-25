import math

# what position did THIS position originate from?
# use the triangle equality / quadratic formula to calculate 
# the originating position of this position
# we can call this function over and over until we hit the 
# base case (a position in the seed string)
def prev_pos(pos, len_seed_str):
    norm_pos = pos - len_seed_str
    rootf = (math.sqrt(8*norm_pos +1) - 1) / 2
    root = int(rootf)
    seq_start = int((root*(root+1))/2) + len_seed_str 
    offset_into_seq = pos - seq_start
    rev_pos = root - offset_into_seq
    prev_pos = root + rev_pos
    return prev_pos
    
def calculate_pos(seed, pos):
    while pos >= len(seed):
        pos = prev_pos(pos, len(seed))
    return seed[pos]

def pass_gen_ultra_fast_zoom_zoom(seed, start, passlen):
    password = ""
    for i in range(start-1, start+passlen-1):
        password+=calculate_pos(seed, i)
    return password
    

print(calculate_pos("ab", 11))

print(pass_gen_ultra_fast_zoom_zoom("abcde", 60, 8))
    
#Seed: ndsmjrhf
#Password start: 1489
#Password length: 16    

print(pass_gen_ultra_fast_zoom_zoom("ndsmjrhf", 1489, 16))
print(pass_gen_ultra_fast_zoom_zoom("ndsmjrhf", 1489+100000000000000, 16))
