with open("input", "r") as f:
    txt = f.read()
    sum_wins = 0
    for line in txt.splitlines():
        line = line[line.find(":")+1:]
        line = line.replace("|", "")
        nums = line.split(" ")
        filt_nums = []
        win_nums = set()
        wins = 0
        for num in nums:
            if num != '':
                filt_nums.append(num)
        print(filt_nums)
        assert len(filt_nums) == 35
        for i,x in enumerate(filt_nums):
            if i < 10:
                win_nums.add(x)
            else:
                if x in win_nums:
                    if wins == 0:
                        wins = 1
                    else:
                        wins*=2
        sum_wins += wins
    print(sum_wins)
