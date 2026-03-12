local Solver = {}

function Solver.part1(input)
	local dial = 50
	local zeroes = 0
	for line in input:gmatch("[^\n]+") do
		local direction = string.sub(line, 1, 1)
		local amount = tonumber(string.sub(line, 2))

		if direction == "L" then
			dial = (dial - amount) % 100

		elseif direction == "R" then
			dial = (dial + amount) % 100
		end
		if dial == 0 then zeroes = zeroes + 1 end
	end 
	return zeroes
end

function Solver.part2(input)
	local dial = 50
	local total_crossings = 0
	for line in input:gmatch("[^\n]+") do
		local direction = string.sub(line, 1, 1)
		local amount = tonumber(string.sub(line, 2))

		if direction == "L" then
			local percentage = (100 - dial) % 100
			local crossings = math.floor((percentage + amount) / 100)
			total_crossings = total_crossings + crossings

			dial = (dial - amount) % 100
		elseif direction == "R" then
			local crossings = math.floor((dial + amount) / 100)
			total_crossings = total_crossings + crossings

			dial = (dial + amount) % 100
		end
	end 

	return total_crossings
end

return Solver