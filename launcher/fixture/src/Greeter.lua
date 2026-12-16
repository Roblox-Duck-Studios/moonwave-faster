--[=[
	@class Greeter

	Says hello. Used to smoke-test the `moonwave` binary.
]=]
local Greeter = {}

--[=[
	Returns a greeting for `name`.

	@param name string -- Who to greet
	@return string
]=]
function Greeter.greet(name: string): string
	return "Hello, " .. name
end

return Greeter
