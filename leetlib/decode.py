
def number_tower(n):
    rows = []
    current_num = 1

    i = 1
    while True:
        row = []
        for j in range(1, i + 1):
            row.append(current_num)
            current_num += 1
        if row[-1] > n:
            break
        rows.append(row)
        i += 1

    right_hand_side = [
        row[-1] for row in rows
    ]

    return right_hand_side



def decode(message_file):
    with open(message_file, "r") as f:
        lines = f.readlines()

        lines_to_process = [1]
        last = 1
        step = 2
        while last < len(lines):
            last += step
            step += 1
            lines_to_process.append(last)

        lines_choosen = []
        for line in lines:
            n, line_text = line.split(" ")
            if int(n) in lines_to_process:
                lines_choosen.append((n, line_text.strip()))

        print(lines_choosen)

        final_lines = [ line[1] for line in sorted(lines_choosen, key= lambda x: x[0]) ] 

        return " ".join(final_lines)



if __name__ == "__main__":
    res = decode("decode_test.txt")
    print("Answer: ", res)
    res = decode("coding_qual_input.txt")
    print(res)

