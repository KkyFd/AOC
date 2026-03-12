local Solver = require("solver")
local input, err = io.open("../../input.txt", "r")
if not input then
    error(err)
end
local puzzle = input:read("*all")
input:close()
print(Solver.part1(puzzle))
print(Solver.part2(puzzle))