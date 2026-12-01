(function(scope){
'use strict';

function F(arity, fun, wrapper) {
  wrapper.a = arity;
  wrapper.f = fun;
  return wrapper;
}

function F2(fun) {
  return F(2, fun, function(a) { return function(b) { return fun(a,b); }; })
}
function F3(fun) {
  return F(3, fun, function(a) {
    return function(b) { return function(c) { return fun(a, b, c); }; };
  });
}
function F4(fun) {
  return F(4, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return fun(a, b, c, d); }; }; };
  });
}
function F5(fun) {
  return F(5, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return fun(a, b, c, d, e); }; }; }; };
  });
}
function F6(fun) {
  return F(6, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return function(f) {
    return fun(a, b, c, d, e, f); }; }; }; }; };
  });
}
function F7(fun) {
  return F(7, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return function(f) {
    return function(g) { return fun(a, b, c, d, e, f, g); }; }; }; }; }; };
  });
}
function F8(fun) {
  return F(8, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return function(f) {
    return function(g) { return function(h) {
    return fun(a, b, c, d, e, f, g, h); }; }; }; }; }; }; };
  });
}
function F9(fun) {
  return F(9, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return function(f) {
    return function(g) { return function(h) { return function(i) {
    return fun(a, b, c, d, e, f, g, h, i); }; }; }; }; }; }; }; };
  });
}

function A2(fun, a, b) {
  return fun.a === 2 ? fun.f(a, b) : fun(a)(b);
}
function A3(fun, a, b, c) {
  return fun.a === 3 ? fun.f(a, b, c) : fun(a)(b)(c);
}
function A4(fun, a, b, c, d) {
  return fun.a === 4 ? fun.f(a, b, c, d) : fun(a)(b)(c)(d);
}
function A5(fun, a, b, c, d, e) {
  return fun.a === 5 ? fun.f(a, b, c, d, e) : fun(a)(b)(c)(d)(e);
}
function A6(fun, a, b, c, d, e, f) {
  return fun.a === 6 ? fun.f(a, b, c, d, e, f) : fun(a)(b)(c)(d)(e)(f);
}
function A7(fun, a, b, c, d, e, f, g) {
  return fun.a === 7 ? fun.f(a, b, c, d, e, f, g) : fun(a)(b)(c)(d)(e)(f)(g);
}
function A8(fun, a, b, c, d, e, f, g, h) {
  return fun.a === 8 ? fun.f(a, b, c, d, e, f, g, h) : fun(a)(b)(c)(d)(e)(f)(g)(h);
}
function A9(fun, a, b, c, d, e, f, g, h, i) {
  return fun.a === 9 ? fun.f(a, b, c, d, e, f, g, h, i) : fun(a)(b)(c)(d)(e)(f)(g)(h)(i);
}




var _JsArray_empty = [];

function _JsArray_singleton(value)
{
    return [value];
}

function _JsArray_length(array)
{
    return array.length;
}

var _JsArray_initialize = F3(function(size, offset, func)
{
    var result = new Array(size);

    for (var i = 0; i < size; i++)
    {
        result[i] = func(offset + i);
    }

    return result;
});

var _JsArray_initializeFromList = F2(function (max, ls)
{
    var result = new Array(max);

    for (var i = 0; i < max && ls.b; i++)
    {
        result[i] = ls.a;
        ls = ls.b;
    }

    result.length = i;
    return _Utils_Tuple2(result, ls);
});

var _JsArray_unsafeGet = F2(function(index, array)
{
    return array[index];
});

var _JsArray_unsafeSet = F3(function(index, value, array)
{
    var length = array.length;
    var result = new Array(length);

    for (var i = 0; i < length; i++)
    {
        result[i] = array[i];
    }

    result[index] = value;
    return result;
});

var _JsArray_push = F2(function(value, array)
{
    var length = array.length;
    var result = new Array(length + 1);

    for (var i = 0; i < length; i++)
    {
        result[i] = array[i];
    }

    result[length] = value;
    return result;
});

var _JsArray_foldl = F3(function(func, acc, array)
{
    var length = array.length;

    for (var i = 0; i < length; i++)
    {
        acc = A2(func, array[i], acc);
    }

    return acc;
});

var _JsArray_foldr = F3(function(func, acc, array)
{
    for (var i = array.length - 1; i >= 0; i--)
    {
        acc = A2(func, array[i], acc);
    }

    return acc;
});

var _JsArray_map = F2(function(func, array)
{
    var length = array.length;
    var result = new Array(length);

    for (var i = 0; i < length; i++)
    {
        result[i] = func(array[i]);
    }

    return result;
});

var _JsArray_indexedMap = F3(function(func, offset, array)
{
    var length = array.length;
    var result = new Array(length);

    for (var i = 0; i < length; i++)
    {
        result[i] = A2(func, offset + i, array[i]);
    }

    return result;
});

var _JsArray_slice = F3(function(from, to, array)
{
    return array.slice(from, to);
});

var _JsArray_appendN = F3(function(n, dest, source)
{
    var destLen = dest.length;
    var itemsToCopy = n - destLen;

    if (itemsToCopy > source.length)
    {
        itemsToCopy = source.length;
    }

    var size = destLen + itemsToCopy;
    var result = new Array(size);

    for (var i = 0; i < destLen; i++)
    {
        result[i] = dest[i];
    }

    for (var i = 0; i < itemsToCopy; i++)
    {
        result[i + destLen] = source[i];
    }

    return result;
});



// LOG

var _Debug_log = F2(function(tag, value)
{
	return value;
});

var _Debug_log_UNUSED = F2(function(tag, value)
{
	console.log(tag + ': ' + _Debug_toString(value));
	return value;
});


// TODOS

function _Debug_todo(moduleName, region)
{
	return function(message) {
		_Debug_crash(8, moduleName, region, message);
	};
}

function _Debug_todoCase(moduleName, region, value)
{
	return function(message) {
		_Debug_crash(9, moduleName, region, value, message);
	};
}


// TO STRING

function _Debug_toString(value)
{
	return '<internals>';
}

function _Debug_toString_UNUSED(value)
{
	return _Debug_toAnsiString(false, value);
}

function _Debug_toAnsiString(ansi, value)
{
	if (typeof value === 'function')
	{
		return _Debug_internalColor(ansi, '<function>');
	}

	if (typeof value === 'boolean')
	{
		return _Debug_ctorColor(ansi, value ? 'True' : 'False');
	}

	if (typeof value === 'number')
	{
		return _Debug_numberColor(ansi, value + '');
	}

	if (value instanceof String)
	{
		return _Debug_charColor(ansi, "'" + _Debug_addSlashes(value, true) + "'");
	}

	if (typeof value === 'string')
	{
		return _Debug_stringColor(ansi, '"' + _Debug_addSlashes(value, false) + '"');
	}

	if (typeof value === 'object' && '$' in value)
	{
		var tag = value.$;

		if (typeof tag === 'number')
		{
			return _Debug_internalColor(ansi, '<internals>');
		}

		if (tag[0] === '#')
		{
			var output = [];
			for (var k in value)
			{
				if (k === '$') continue;
				output.push(_Debug_toAnsiString(ansi, value[k]));
			}
			return '(' + output.join(',') + ')';
		}

		if (tag === 'Set_elm_builtin')
		{
			return _Debug_ctorColor(ansi, 'Set')
				+ _Debug_fadeColor(ansi, '.fromList') + ' '
				+ _Debug_toAnsiString(ansi, $elm$core$Set$toList(value));
		}

		if (tag === 'RBNode_elm_builtin' || tag === 'RBEmpty_elm_builtin')
		{
			return _Debug_ctorColor(ansi, 'Dict')
				+ _Debug_fadeColor(ansi, '.fromList') + ' '
				+ _Debug_toAnsiString(ansi, $elm$core$Dict$toList(value));
		}

		if (tag === 'Array_elm_builtin')
		{
			return _Debug_ctorColor(ansi, 'Array')
				+ _Debug_fadeColor(ansi, '.fromList') + ' '
				+ _Debug_toAnsiString(ansi, $elm$core$Array$toList(value));
		}

		if (tag === '::' || tag === '[]')
		{
			var output = '[';

			value.b && (output += _Debug_toAnsiString(ansi, value.a), value = value.b)

			for (; value.b; value = value.b) // WHILE_CONS
			{
				output += ',' + _Debug_toAnsiString(ansi, value.a);
			}
			return output + ']';
		}

		var output = '';
		for (var i in value)
		{
			if (i === '$') continue;
			var str = _Debug_toAnsiString(ansi, value[i]);
			var c0 = str[0];
			var parenless = c0 === '{' || c0 === '(' || c0 === '[' || c0 === '<' || c0 === '"' || str.indexOf(' ') < 0;
			output += ' ' + (parenless ? str : '(' + str + ')');
		}
		return _Debug_ctorColor(ansi, tag) + output;
	}

	if (typeof DataView === 'function' && value instanceof DataView)
	{
		return _Debug_stringColor(ansi, '<' + value.byteLength + ' bytes>');
	}

	if (typeof File !== 'undefined' && value instanceof File)
	{
		return _Debug_internalColor(ansi, '<' + value.name + '>');
	}

	if (typeof value === 'object')
	{
		var output = [];
		for (var key in value)
		{
			var field = key[0] === '_' ? key.slice(1) : key;
			output.push(_Debug_fadeColor(ansi, field) + ' = ' + _Debug_toAnsiString(ansi, value[key]));
		}
		if (output.length === 0)
		{
			return '{}';
		}
		return '{ ' + output.join(', ') + ' }';
	}

	return _Debug_internalColor(ansi, '<internals>');
}

function _Debug_addSlashes(str, isChar)
{
	var s = str
		.replace(/\\/g, '\\\\')
		.replace(/\n/g, '\\n')
		.replace(/\t/g, '\\t')
		.replace(/\r/g, '\\r')
		.replace(/\v/g, '\\v')
		.replace(/\0/g, '\\0');

	if (isChar)
	{
		return s.replace(/\'/g, '\\\'');
	}
	else
	{
		return s.replace(/\"/g, '\\"');
	}
}

function _Debug_ctorColor(ansi, string)
{
	return ansi ? '\x1b[96m' + string + '\x1b[0m' : string;
}

function _Debug_numberColor(ansi, string)
{
	return ansi ? '\x1b[95m' + string + '\x1b[0m' : string;
}

function _Debug_stringColor(ansi, string)
{
	return ansi ? '\x1b[93m' + string + '\x1b[0m' : string;
}

function _Debug_charColor(ansi, string)
{
	return ansi ? '\x1b[92m' + string + '\x1b[0m' : string;
}

function _Debug_fadeColor(ansi, string)
{
	return ansi ? '\x1b[37m' + string + '\x1b[0m' : string;
}

function _Debug_internalColor(ansi, string)
{
	return ansi ? '\x1b[36m' + string + '\x1b[0m' : string;
}

function _Debug_toHexDigit(n)
{
	return String.fromCharCode(n < 10 ? 48 + n : 55 + n);
}


// CRASH


function _Debug_crash(identifier)
{
	throw new Error('https://github.com/elm/core/blob/1.0.0/hints/' + identifier + '.md');
}


function _Debug_crash_UNUSED(identifier, fact1, fact2, fact3, fact4)
{
	switch(identifier)
	{
		case 0:
			throw new Error('What node should I take over? In JavaScript I need something like:\n\n    Elm.Main.init({\n        node: document.getElementById("elm-node")\n    })\n\nYou need to do this with any Browser.sandbox or Browser.element program.');

		case 1:
			throw new Error('Browser.application programs cannot handle URLs like this:\n\n    ' + document.location.href + '\n\nWhat is the root? The root of your file system? Try looking at this program with `elm reactor` or some other server.');

		case 2:
			var jsonErrorString = fact1;
			throw new Error('Problem with the flags given to your Elm program on initialization.\n\n' + jsonErrorString);

		case 3:
			var portName = fact1;
			throw new Error('There can only be one port named `' + portName + '`, but your program has multiple.');

		case 4:
			var portName = fact1;
			var problem = fact2;
			throw new Error('Trying to send an unexpected type of value through port `' + portName + '`:\n' + problem);

		case 5:
			throw new Error('Trying to use `(==)` on functions.\nThere is no way to know if functions are "the same" in the Elm sense.\nRead more about this at https://package.elm-lang.org/packages/elm/core/latest/Basics#== which describes why it is this way and what the better version will look like.');

		case 6:
			var moduleName = fact1;
			throw new Error('Your page is loading multiple Elm scripts with a module named ' + moduleName + '. Maybe a duplicate script is getting loaded accidentally? If not, rename one of them so I know which is which!');

		case 8:
			var moduleName = fact1;
			var region = fact2;
			var message = fact3;
			throw new Error('TODO in module `' + moduleName + '` ' + _Debug_regionToString(region) + '\n\n' + message);

		case 9:
			var moduleName = fact1;
			var region = fact2;
			var value = fact3;
			var message = fact4;
			throw new Error(
				'TODO in module `' + moduleName + '` from the `case` expression '
				+ _Debug_regionToString(region) + '\n\nIt received the following value:\n\n    '
				+ _Debug_toString(value).replace('\n', '\n    ')
				+ '\n\nBut the branch that handles it says:\n\n    ' + message.replace('\n', '\n    ')
			);

		case 10:
			throw new Error('Bug in https://github.com/elm/virtual-dom/issues');

		case 11:
			throw new Error('Cannot perform mod 0. Division by zero error.');
	}
}

function _Debug_regionToString(region)
{
	if (region.aT.a6 === region.bl.a6)
	{
		return 'on line ' + region.aT.a6;
	}
	return 'on lines ' + region.aT.a6 + ' through ' + region.bl.a6;
}



// EQUALITY

function _Utils_eq(x, y)
{
	for (
		var pair, stack = [], isEqual = _Utils_eqHelp(x, y, 0, stack);
		isEqual && (pair = stack.pop());
		isEqual = _Utils_eqHelp(pair.a, pair.b, 0, stack)
		)
	{}

	return isEqual;
}

function _Utils_eqHelp(x, y, depth, stack)
{
	if (x === y)
	{
		return true;
	}

	if (typeof x !== 'object' || x === null || y === null)
	{
		typeof x === 'function' && _Debug_crash(5);
		return false;
	}

	if (depth > 100)
	{
		stack.push(_Utils_Tuple2(x,y));
		return true;
	}

	/**_UNUSED/
	if (x.$ === 'Set_elm_builtin')
	{
		x = $elm$core$Set$toList(x);
		y = $elm$core$Set$toList(y);
	}
	if (x.$ === 'RBNode_elm_builtin' || x.$ === 'RBEmpty_elm_builtin')
	{
		x = $elm$core$Dict$toList(x);
		y = $elm$core$Dict$toList(y);
	}
	//*/

	/**/
	if (x.$ < 0)
	{
		x = $elm$core$Dict$toList(x);
		y = $elm$core$Dict$toList(y);
	}
	//*/

	for (var key in x)
	{
		if (!_Utils_eqHelp(x[key], y[key], depth + 1, stack))
		{
			return false;
		}
	}
	return true;
}

var _Utils_equal = F2(_Utils_eq);
var _Utils_notEqual = F2(function(a, b) { return !_Utils_eq(a,b); });



// COMPARISONS

// Code in Generate/JavaScript.hs, Basics.js, and List.js depends on
// the particular integer values assigned to LT, EQ, and GT.

function _Utils_cmp(x, y, ord)
{
	if (typeof x !== 'object')
	{
		return x === y ? /*EQ*/ 0 : x < y ? /*LT*/ -1 : /*GT*/ 1;
	}

	/**_UNUSED/
	if (x instanceof String)
	{
		var a = x.valueOf();
		var b = y.valueOf();
		return a === b ? 0 : a < b ? -1 : 1;
	}
	//*/

	/**/
	if (typeof x.$ === 'undefined')
	//*/
	/**_UNUSED/
	if (x.$[0] === '#')
	//*/
	{
		return (ord = _Utils_cmp(x.a, y.a))
			? ord
			: (ord = _Utils_cmp(x.b, y.b))
				? ord
				: _Utils_cmp(x.c, y.c);
	}

	// traverse conses until end of a list or a mismatch
	for (; x.b && y.b && !(ord = _Utils_cmp(x.a, y.a)); x = x.b, y = y.b) {} // WHILE_CONSES
	return ord || (x.b ? /*GT*/ 1 : y.b ? /*LT*/ -1 : /*EQ*/ 0);
}

var _Utils_lt = F2(function(a, b) { return _Utils_cmp(a, b) < 0; });
var _Utils_le = F2(function(a, b) { return _Utils_cmp(a, b) < 1; });
var _Utils_gt = F2(function(a, b) { return _Utils_cmp(a, b) > 0; });
var _Utils_ge = F2(function(a, b) { return _Utils_cmp(a, b) >= 0; });

var _Utils_compare = F2(function(x, y)
{
	var n = _Utils_cmp(x, y);
	return n < 0 ? $elm$core$Basics$LT : n ? $elm$core$Basics$GT : $elm$core$Basics$EQ;
});


// COMMON VALUES

var _Utils_Tuple0 = 0;
var _Utils_Tuple0_UNUSED = { $: '#0' };

function _Utils_Tuple2(a, b) { return { a: a, b: b }; }
function _Utils_Tuple2_UNUSED(a, b) { return { $: '#2', a: a, b: b }; }

function _Utils_Tuple3(a, b, c) { return { a: a, b: b, c: c }; }
function _Utils_Tuple3_UNUSED(a, b, c) { return { $: '#3', a: a, b: b, c: c }; }

function _Utils_chr(c) { return c; }
function _Utils_chr_UNUSED(c) { return new String(c); }


// RECORDS

function _Utils_update(oldRecord, updatedFields)
{
	var newRecord = {};

	for (var key in oldRecord)
	{
		newRecord[key] = oldRecord[key];
	}

	for (var key in updatedFields)
	{
		newRecord[key] = updatedFields[key];
	}

	return newRecord;
}


// APPEND

var _Utils_append = F2(_Utils_ap);

function _Utils_ap(xs, ys)
{
	// append Strings
	if (typeof xs === 'string')
	{
		return xs + ys;
	}

	// append Lists
	if (!xs.b)
	{
		return ys;
	}
	var root = _List_Cons(xs.a, ys);
	xs = xs.b
	for (var curr = root; xs.b; xs = xs.b) // WHILE_CONS
	{
		curr = curr.b = _List_Cons(xs.a, ys);
	}
	return root;
}



var _List_Nil = { $: 0 };
var _List_Nil_UNUSED = { $: '[]' };

function _List_Cons(hd, tl) { return { $: 1, a: hd, b: tl }; }
function _List_Cons_UNUSED(hd, tl) { return { $: '::', a: hd, b: tl }; }


var _List_cons = F2(_List_Cons);

function _List_fromArray(arr)
{
	var out = _List_Nil;
	for (var i = arr.length; i--; )
	{
		out = _List_Cons(arr[i], out);
	}
	return out;
}

function _List_toArray(xs)
{
	for (var out = []; xs.b; xs = xs.b) // WHILE_CONS
	{
		out.push(xs.a);
	}
	return out;
}

var _List_map2 = F3(function(f, xs, ys)
{
	for (var arr = []; xs.b && ys.b; xs = xs.b, ys = ys.b) // WHILE_CONSES
	{
		arr.push(A2(f, xs.a, ys.a));
	}
	return _List_fromArray(arr);
});

var _List_map3 = F4(function(f, xs, ys, zs)
{
	for (var arr = []; xs.b && ys.b && zs.b; xs = xs.b, ys = ys.b, zs = zs.b) // WHILE_CONSES
	{
		arr.push(A3(f, xs.a, ys.a, zs.a));
	}
	return _List_fromArray(arr);
});

var _List_map4 = F5(function(f, ws, xs, ys, zs)
{
	for (var arr = []; ws.b && xs.b && ys.b && zs.b; ws = ws.b, xs = xs.b, ys = ys.b, zs = zs.b) // WHILE_CONSES
	{
		arr.push(A4(f, ws.a, xs.a, ys.a, zs.a));
	}
	return _List_fromArray(arr);
});

var _List_map5 = F6(function(f, vs, ws, xs, ys, zs)
{
	for (var arr = []; vs.b && ws.b && xs.b && ys.b && zs.b; vs = vs.b, ws = ws.b, xs = xs.b, ys = ys.b, zs = zs.b) // WHILE_CONSES
	{
		arr.push(A5(f, vs.a, ws.a, xs.a, ys.a, zs.a));
	}
	return _List_fromArray(arr);
});

var _List_sortBy = F2(function(f, xs)
{
	return _List_fromArray(_List_toArray(xs).sort(function(a, b) {
		return _Utils_cmp(f(a), f(b));
	}));
});

var _List_sortWith = F2(function(f, xs)
{
	return _List_fromArray(_List_toArray(xs).sort(function(a, b) {
		var ord = A2(f, a, b);
		return ord === $elm$core$Basics$EQ ? 0 : ord === $elm$core$Basics$LT ? -1 : 1;
	}));
});



// MATH

var _Basics_add = F2(function(a, b) { return a + b; });
var _Basics_sub = F2(function(a, b) { return a - b; });
var _Basics_mul = F2(function(a, b) { return a * b; });
var _Basics_fdiv = F2(function(a, b) { return a / b; });
var _Basics_idiv = F2(function(a, b) { return (a / b) | 0; });
var _Basics_pow = F2(Math.pow);

var _Basics_remainderBy = F2(function(b, a) { return a % b; });

// https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/divmodnote-letter.pdf
var _Basics_modBy = F2(function(modulus, x)
{
	var answer = x % modulus;
	return modulus === 0
		? _Debug_crash(11)
		:
	((answer > 0 && modulus < 0) || (answer < 0 && modulus > 0))
		? answer + modulus
		: answer;
});


// TRIGONOMETRY

var _Basics_pi = Math.PI;
var _Basics_e = Math.E;
var _Basics_cos = Math.cos;
var _Basics_sin = Math.sin;
var _Basics_tan = Math.tan;
var _Basics_acos = Math.acos;
var _Basics_asin = Math.asin;
var _Basics_atan = Math.atan;
var _Basics_atan2 = F2(Math.atan2);


// MORE MATH

function _Basics_toFloat(x) { return x; }
function _Basics_truncate(n) { return n | 0; }
function _Basics_isInfinite(n) { return n === Infinity || n === -Infinity; }

var _Basics_ceiling = Math.ceil;
var _Basics_floor = Math.floor;
var _Basics_round = Math.round;
var _Basics_sqrt = Math.sqrt;
var _Basics_log = Math.log;
var _Basics_isNaN = isNaN;


// BOOLEANS

function _Basics_not(bool) { return !bool; }
var _Basics_and = F2(function(a, b) { return a && b; });
var _Basics_or  = F2(function(a, b) { return a || b; });
var _Basics_xor = F2(function(a, b) { return a !== b; });



var _String_cons = F2(function(chr, str)
{
	return chr + str;
});

function _String_uncons(string)
{
	var word = string.charCodeAt(0);
	return !isNaN(word)
		? $elm$core$Maybe$Just(
			0xD800 <= word && word <= 0xDBFF
				? _Utils_Tuple2(_Utils_chr(string[0] + string[1]), string.slice(2))
				: _Utils_Tuple2(_Utils_chr(string[0]), string.slice(1))
		)
		: $elm$core$Maybe$Nothing;
}

var _String_append = F2(function(a, b)
{
	return a + b;
});

function _String_length(str)
{
	return str.length;
}

var _String_map = F2(function(func, string)
{
	var len = string.length;
	var array = new Array(len);
	var i = 0;
	while (i < len)
	{
		var word = string.charCodeAt(i);
		if (0xD800 <= word && word <= 0xDBFF)
		{
			array[i] = func(_Utils_chr(string[i] + string[i+1]));
			i += 2;
			continue;
		}
		array[i] = func(_Utils_chr(string[i]));
		i++;
	}
	return array.join('');
});

var _String_filter = F2(function(isGood, str)
{
	var arr = [];
	var len = str.length;
	var i = 0;
	while (i < len)
	{
		var char = str[i];
		var word = str.charCodeAt(i);
		i++;
		if (0xD800 <= word && word <= 0xDBFF)
		{
			char += str[i];
			i++;
		}

		if (isGood(_Utils_chr(char)))
		{
			arr.push(char);
		}
	}
	return arr.join('');
});

function _String_reverse(str)
{
	var len = str.length;
	var arr = new Array(len);
	var i = 0;
	while (i < len)
	{
		var word = str.charCodeAt(i);
		if (0xD800 <= word && word <= 0xDBFF)
		{
			arr[len - i] = str[i + 1];
			i++;
			arr[len - i] = str[i - 1];
			i++;
		}
		else
		{
			arr[len - i] = str[i];
			i++;
		}
	}
	return arr.join('');
}

var _String_foldl = F3(function(func, state, string)
{
	var len = string.length;
	var i = 0;
	while (i < len)
	{
		var char = string[i];
		var word = string.charCodeAt(i);
		i++;
		if (0xD800 <= word && word <= 0xDBFF)
		{
			char += string[i];
			i++;
		}
		state = A2(func, _Utils_chr(char), state);
	}
	return state;
});

var _String_foldr = F3(function(func, state, string)
{
	var i = string.length;
	while (i--)
	{
		var char = string[i];
		var word = string.charCodeAt(i);
		if (0xDC00 <= word && word <= 0xDFFF)
		{
			i--;
			char = string[i] + char;
		}
		state = A2(func, _Utils_chr(char), state);
	}
	return state;
});

var _String_split = F2(function(sep, str)
{
	return str.split(sep);
});

var _String_join = F2(function(sep, strs)
{
	return strs.join(sep);
});

var _String_slice = F3(function(start, end, str) {
	return str.slice(start, end);
});

function _String_trim(str)
{
	return str.trim();
}

function _String_trimLeft(str)
{
	return str.replace(/^\s+/, '');
}

function _String_trimRight(str)
{
	return str.replace(/\s+$/, '');
}

function _String_words(str)
{
	return _List_fromArray(str.trim().split(/\s+/g));
}

function _String_lines(str)
{
	return _List_fromArray(str.split(/\r\n|\r|\n/g));
}

function _String_toUpper(str)
{
	return str.toUpperCase();
}

function _String_toLower(str)
{
	return str.toLowerCase();
}

var _String_any = F2(function(isGood, string)
{
	var i = string.length;
	while (i--)
	{
		var char = string[i];
		var word = string.charCodeAt(i);
		if (0xDC00 <= word && word <= 0xDFFF)
		{
			i--;
			char = string[i] + char;
		}
		if (isGood(_Utils_chr(char)))
		{
			return true;
		}
	}
	return false;
});

var _String_all = F2(function(isGood, string)
{
	var i = string.length;
	while (i--)
	{
		var char = string[i];
		var word = string.charCodeAt(i);
		if (0xDC00 <= word && word <= 0xDFFF)
		{
			i--;
			char = string[i] + char;
		}
		if (!isGood(_Utils_chr(char)))
		{
			return false;
		}
	}
	return true;
});

var _String_contains = F2(function(sub, str)
{
	return str.indexOf(sub) > -1;
});

var _String_startsWith = F2(function(sub, str)
{
	return str.indexOf(sub) === 0;
});

var _String_endsWith = F2(function(sub, str)
{
	return str.length >= sub.length &&
		str.lastIndexOf(sub) === str.length - sub.length;
});

var _String_indexes = F2(function(sub, str)
{
	var subLen = sub.length;

	if (subLen < 1)
	{
		return _List_Nil;
	}

	var i = 0;
	var is = [];

	while ((i = str.indexOf(sub, i)) > -1)
	{
		is.push(i);
		i = i + subLen;
	}

	return _List_fromArray(is);
});


// TO STRING

function _String_fromNumber(number)
{
	return number + '';
}


// INT CONVERSIONS

function _String_toInt(str)
{
	var total = 0;
	var code0 = str.charCodeAt(0);
	var start = code0 == 0x2B /* + */ || code0 == 0x2D /* - */ ? 1 : 0;

	for (var i = start; i < str.length; ++i)
	{
		var code = str.charCodeAt(i);
		if (code < 0x30 || 0x39 < code)
		{
			return $elm$core$Maybe$Nothing;
		}
		total = 10 * total + code - 0x30;
	}

	return i == start
		? $elm$core$Maybe$Nothing
		: $elm$core$Maybe$Just(code0 == 0x2D ? -total : total);
}


// FLOAT CONVERSIONS

function _String_toFloat(s)
{
	// check if it is a hex, octal, or binary number
	if (s.length === 0 || /[\sxbo]/.test(s))
	{
		return $elm$core$Maybe$Nothing;
	}
	var n = +s;
	// faster isNaN check
	return n === n ? $elm$core$Maybe$Just(n) : $elm$core$Maybe$Nothing;
}

function _String_fromList(chars)
{
	return _List_toArray(chars).join('');
}




function _Char_toCode(char)
{
	var code = char.charCodeAt(0);
	if (0xD800 <= code && code <= 0xDBFF)
	{
		return (code - 0xD800) * 0x400 + char.charCodeAt(1) - 0xDC00 + 0x10000
	}
	return code;
}

function _Char_fromCode(code)
{
	return _Utils_chr(
		(code < 0 || 0x10FFFF < code)
			? '\uFFFD'
			:
		(code <= 0xFFFF)
			? String.fromCharCode(code)
			:
		(code -= 0x10000,
			String.fromCharCode(Math.floor(code / 0x400) + 0xD800, code % 0x400 + 0xDC00)
		)
	);
}

function _Char_toUpper(char)
{
	return _Utils_chr(char.toUpperCase());
}

function _Char_toLower(char)
{
	return _Utils_chr(char.toLowerCase());
}

function _Char_toLocaleUpper(char)
{
	return _Utils_chr(char.toLocaleUpperCase());
}

function _Char_toLocaleLower(char)
{
	return _Utils_chr(char.toLocaleLowerCase());
}



/**_UNUSED/
function _Json_errorToString(error)
{
	return $elm$json$Json$Decode$errorToString(error);
}
//*/


// CORE DECODERS

function _Json_succeed(msg)
{
	return {
		$: 0,
		a: msg
	};
}

function _Json_fail(msg)
{
	return {
		$: 1,
		a: msg
	};
}

function _Json_decodePrim(decoder)
{
	return { $: 2, b: decoder };
}

var _Json_decodeInt = _Json_decodePrim(function(value) {
	return (typeof value !== 'number')
		? _Json_expecting('an INT', value)
		:
	(-2147483647 < value && value < 2147483647 && (value | 0) === value)
		? $elm$core$Result$Ok(value)
		:
	(isFinite(value) && !(value % 1))
		? $elm$core$Result$Ok(value)
		: _Json_expecting('an INT', value);
});

var _Json_decodeBool = _Json_decodePrim(function(value) {
	return (typeof value === 'boolean')
		? $elm$core$Result$Ok(value)
		: _Json_expecting('a BOOL', value);
});

var _Json_decodeFloat = _Json_decodePrim(function(value) {
	return (typeof value === 'number')
		? $elm$core$Result$Ok(value)
		: _Json_expecting('a FLOAT', value);
});

var _Json_decodeValue = _Json_decodePrim(function(value) {
	return $elm$core$Result$Ok(_Json_wrap(value));
});

var _Json_decodeString = _Json_decodePrim(function(value) {
	return (typeof value === 'string')
		? $elm$core$Result$Ok(value)
		: (value instanceof String)
			? $elm$core$Result$Ok(value + '')
			: _Json_expecting('a STRING', value);
});

function _Json_decodeList(decoder) { return { $: 3, b: decoder }; }
function _Json_decodeArray(decoder) { return { $: 4, b: decoder }; }

function _Json_decodeNull(value) { return { $: 5, c: value }; }

var _Json_decodeField = F2(function(field, decoder)
{
	return {
		$: 6,
		d: field,
		b: decoder
	};
});

var _Json_decodeIndex = F2(function(index, decoder)
{
	return {
		$: 7,
		e: index,
		b: decoder
	};
});

function _Json_decodeKeyValuePairs(decoder)
{
	return {
		$: 8,
		b: decoder
	};
}

function _Json_mapMany(f, decoders)
{
	return {
		$: 9,
		f: f,
		g: decoders
	};
}

var _Json_andThen = F2(function(callback, decoder)
{
	return {
		$: 10,
		b: decoder,
		h: callback
	};
});

function _Json_oneOf(decoders)
{
	return {
		$: 11,
		g: decoders
	};
}


// DECODING OBJECTS

var _Json_map1 = F2(function(f, d1)
{
	return _Json_mapMany(f, [d1]);
});

var _Json_map2 = F3(function(f, d1, d2)
{
	return _Json_mapMany(f, [d1, d2]);
});

var _Json_map3 = F4(function(f, d1, d2, d3)
{
	return _Json_mapMany(f, [d1, d2, d3]);
});

var _Json_map4 = F5(function(f, d1, d2, d3, d4)
{
	return _Json_mapMany(f, [d1, d2, d3, d4]);
});

var _Json_map5 = F6(function(f, d1, d2, d3, d4, d5)
{
	return _Json_mapMany(f, [d1, d2, d3, d4, d5]);
});

var _Json_map6 = F7(function(f, d1, d2, d3, d4, d5, d6)
{
	return _Json_mapMany(f, [d1, d2, d3, d4, d5, d6]);
});

var _Json_map7 = F8(function(f, d1, d2, d3, d4, d5, d6, d7)
{
	return _Json_mapMany(f, [d1, d2, d3, d4, d5, d6, d7]);
});

var _Json_map8 = F9(function(f, d1, d2, d3, d4, d5, d6, d7, d8)
{
	return _Json_mapMany(f, [d1, d2, d3, d4, d5, d6, d7, d8]);
});


// DECODE

var _Json_runOnString = F2(function(decoder, string)
{
	try
	{
		var value = JSON.parse(string);
		return _Json_runHelp(decoder, value);
	}
	catch (e)
	{
		return $elm$core$Result$Err(A2($elm$json$Json$Decode$Failure, 'This is not valid JSON! ' + e.message, _Json_wrap(string)));
	}
});

var _Json_run = F2(function(decoder, value)
{
	return _Json_runHelp(decoder, _Json_unwrap(value));
});

function _Json_runHelp(decoder, value)
{
	switch (decoder.$)
	{
		case 2:
			return decoder.b(value);

		case 5:
			return (value === null)
				? $elm$core$Result$Ok(decoder.c)
				: _Json_expecting('null', value);

		case 3:
			if (!_Json_isArray(value))
			{
				return _Json_expecting('a LIST', value);
			}
			return _Json_runArrayDecoder(decoder.b, value, _List_fromArray);

		case 4:
			if (!_Json_isArray(value))
			{
				return _Json_expecting('an ARRAY', value);
			}
			return _Json_runArrayDecoder(decoder.b, value, _Json_toElmArray);

		case 6:
			var field = decoder.d;
			if (typeof value !== 'object' || value === null || !(field in value))
			{
				return _Json_expecting('an OBJECT with a field named `' + field + '`', value);
			}
			var result = _Json_runHelp(decoder.b, value[field]);
			return ($elm$core$Result$isOk(result)) ? result : $elm$core$Result$Err(A2($elm$json$Json$Decode$Field, field, result.a));

		case 7:
			var index = decoder.e;
			if (!_Json_isArray(value))
			{
				return _Json_expecting('an ARRAY', value);
			}
			if (index >= value.length)
			{
				return _Json_expecting('a LONGER array. Need index ' + index + ' but only see ' + value.length + ' entries', value);
			}
			var result = _Json_runHelp(decoder.b, value[index]);
			return ($elm$core$Result$isOk(result)) ? result : $elm$core$Result$Err(A2($elm$json$Json$Decode$Index, index, result.a));

		case 8:
			if (typeof value !== 'object' || value === null || _Json_isArray(value))
			{
				return _Json_expecting('an OBJECT', value);
			}

			var keyValuePairs = _List_Nil;
			// TODO test perf of Object.keys and switch when support is good enough
			for (var key in value)
			{
				if (Object.prototype.hasOwnProperty.call(value, key))
				{
					var result = _Json_runHelp(decoder.b, value[key]);
					if (!$elm$core$Result$isOk(result))
					{
						return $elm$core$Result$Err(A2($elm$json$Json$Decode$Field, key, result.a));
					}
					keyValuePairs = _List_Cons(_Utils_Tuple2(key, result.a), keyValuePairs);
				}
			}
			return $elm$core$Result$Ok($elm$core$List$reverse(keyValuePairs));

		case 9:
			var answer = decoder.f;
			var decoders = decoder.g;
			for (var i = 0; i < decoders.length; i++)
			{
				var result = _Json_runHelp(decoders[i], value);
				if (!$elm$core$Result$isOk(result))
				{
					return result;
				}
				answer = answer(result.a);
			}
			return $elm$core$Result$Ok(answer);

		case 10:
			var result = _Json_runHelp(decoder.b, value);
			return (!$elm$core$Result$isOk(result))
				? result
				: _Json_runHelp(decoder.h(result.a), value);

		case 11:
			var errors = _List_Nil;
			for (var temp = decoder.g; temp.b; temp = temp.b) // WHILE_CONS
			{
				var result = _Json_runHelp(temp.a, value);
				if ($elm$core$Result$isOk(result))
				{
					return result;
				}
				errors = _List_Cons(result.a, errors);
			}
			return $elm$core$Result$Err($elm$json$Json$Decode$OneOf($elm$core$List$reverse(errors)));

		case 1:
			return $elm$core$Result$Err(A2($elm$json$Json$Decode$Failure, decoder.a, _Json_wrap(value)));

		case 0:
			return $elm$core$Result$Ok(decoder.a);
	}
}

function _Json_runArrayDecoder(decoder, value, toElmValue)
{
	var len = value.length;
	var array = new Array(len);
	for (var i = 0; i < len; i++)
	{
		var result = _Json_runHelp(decoder, value[i]);
		if (!$elm$core$Result$isOk(result))
		{
			return $elm$core$Result$Err(A2($elm$json$Json$Decode$Index, i, result.a));
		}
		array[i] = result.a;
	}
	return $elm$core$Result$Ok(toElmValue(array));
}

function _Json_isArray(value)
{
	return Array.isArray(value) || (typeof FileList !== 'undefined' && value instanceof FileList);
}

function _Json_toElmArray(array)
{
	return A2($elm$core$Array$initialize, array.length, function(i) { return array[i]; });
}

function _Json_expecting(type, value)
{
	return $elm$core$Result$Err(A2($elm$json$Json$Decode$Failure, 'Expecting ' + type, _Json_wrap(value)));
}


// EQUALITY

function _Json_equality(x, y)
{
	if (x === y)
	{
		return true;
	}

	if (x.$ !== y.$)
	{
		return false;
	}

	switch (x.$)
	{
		case 0:
		case 1:
			return x.a === y.a;

		case 2:
			return x.b === y.b;

		case 5:
			return x.c === y.c;

		case 3:
		case 4:
		case 8:
			return _Json_equality(x.b, y.b);

		case 6:
			return x.d === y.d && _Json_equality(x.b, y.b);

		case 7:
			return x.e === y.e && _Json_equality(x.b, y.b);

		case 9:
			return x.f === y.f && _Json_listEquality(x.g, y.g);

		case 10:
			return x.h === y.h && _Json_equality(x.b, y.b);

		case 11:
			return _Json_listEquality(x.g, y.g);
	}
}

function _Json_listEquality(aDecoders, bDecoders)
{
	var len = aDecoders.length;
	if (len !== bDecoders.length)
	{
		return false;
	}
	for (var i = 0; i < len; i++)
	{
		if (!_Json_equality(aDecoders[i], bDecoders[i]))
		{
			return false;
		}
	}
	return true;
}


// ENCODE

var _Json_encode = F2(function(indentLevel, value)
{
	return JSON.stringify(_Json_unwrap(value), null, indentLevel) + '';
});

function _Json_wrap_UNUSED(value) { return { $: 0, a: value }; }
function _Json_unwrap_UNUSED(value) { return value.a; }

function _Json_wrap(value) { return value; }
function _Json_unwrap(value) { return value; }

function _Json_emptyArray() { return []; }
function _Json_emptyObject() { return {}; }

var _Json_addField = F3(function(key, value, object)
{
	var unwrapped = _Json_unwrap(value);
	if (!(key === 'toJSON' && typeof unwrapped === 'function'))
	{
		object[key] = unwrapped;
	}
	return object;
});

function _Json_addEntry(func)
{
	return F2(function(entry, array)
	{
		array.push(_Json_unwrap(func(entry)));
		return array;
	});
}

var _Json_encodeNull = _Json_wrap(null);



// TASKS

function _Scheduler_succeed(value)
{
	return {
		$: 0,
		a: value
	};
}

function _Scheduler_fail(error)
{
	return {
		$: 1,
		a: error
	};
}

function _Scheduler_binding(callback)
{
	return {
		$: 2,
		b: callback,
		c: null
	};
}

var _Scheduler_andThen = F2(function(callback, task)
{
	return {
		$: 3,
		b: callback,
		d: task
	};
});

var _Scheduler_onError = F2(function(callback, task)
{
	return {
		$: 4,
		b: callback,
		d: task
	};
});

function _Scheduler_receive(callback)
{
	return {
		$: 5,
		b: callback
	};
}


// PROCESSES

var _Scheduler_guid = 0;

function _Scheduler_rawSpawn(task)
{
	var proc = {
		$: 0,
		e: _Scheduler_guid++,
		f: task,
		g: null,
		h: []
	};

	_Scheduler_enqueue(proc);

	return proc;
}

function _Scheduler_spawn(task)
{
	return _Scheduler_binding(function(callback) {
		callback(_Scheduler_succeed(_Scheduler_rawSpawn(task)));
	});
}

function _Scheduler_rawSend(proc, msg)
{
	proc.h.push(msg);
	_Scheduler_enqueue(proc);
}

var _Scheduler_send = F2(function(proc, msg)
{
	return _Scheduler_binding(function(callback) {
		_Scheduler_rawSend(proc, msg);
		callback(_Scheduler_succeed(_Utils_Tuple0));
	});
});

function _Scheduler_kill(proc)
{
	return _Scheduler_binding(function(callback) {
		var task = proc.f;
		if (task.$ === 2 && task.c)
		{
			task.c();
		}

		proc.f = null;

		callback(_Scheduler_succeed(_Utils_Tuple0));
	});
}


/* STEP PROCESSES

type alias Process =
  { $ : tag
  , id : unique_id
  , root : Task
  , stack : null | { $: SUCCEED | FAIL, a: callback, b: stack }
  , mailbox : [msg]
  }

*/


var _Scheduler_working = false;
var _Scheduler_queue = [];


function _Scheduler_enqueue(proc)
{
	_Scheduler_queue.push(proc);
	if (_Scheduler_working)
	{
		return;
	}
	_Scheduler_working = true;
	while (proc = _Scheduler_queue.shift())
	{
		_Scheduler_step(proc);
	}
	_Scheduler_working = false;
}


function _Scheduler_step(proc)
{
	while (proc.f)
	{
		var rootTag = proc.f.$;
		if (rootTag === 0 || rootTag === 1)
		{
			while (proc.g && proc.g.$ !== rootTag)
			{
				proc.g = proc.g.i;
			}
			if (!proc.g)
			{
				return;
			}
			proc.f = proc.g.b(proc.f.a);
			proc.g = proc.g.i;
		}
		else if (rootTag === 2)
		{
			proc.f.c = proc.f.b(function(newRoot) {
				proc.f = newRoot;
				_Scheduler_enqueue(proc);
			});
			return;
		}
		else if (rootTag === 5)
		{
			if (proc.h.length === 0)
			{
				return;
			}
			proc.f = proc.f.b(proc.h.shift());
		}
		else // if (rootTag === 3 || rootTag === 4)
		{
			proc.g = {
				$: rootTag === 3 ? 0 : 1,
				b: proc.f.b,
				i: proc.g
			};
			proc.f = proc.f.d;
		}
	}
}



function _Process_sleep(time)
{
	return _Scheduler_binding(function(callback) {
		var id = setTimeout(function() {
			callback(_Scheduler_succeed(_Utils_Tuple0));
		}, time);

		return function() { clearTimeout(id); };
	});
}




// PROGRAMS


var _Platform_worker = F4(function(impl, flagDecoder, debugMetadata, args)
{
	return _Platform_initialize(
		flagDecoder,
		args,
		impl.hj,
		impl.kR,
		impl.kl,
		function() { return function() {} }
	);
});



// INITIALIZE A PROGRAM


function _Platform_initialize(flagDecoder, args, init, update, subscriptions, stepperBuilder)
{
	var result = A2(_Json_run, flagDecoder, _Json_wrap(args ? args['flags'] : undefined));
	$elm$core$Result$isOk(result) || _Debug_crash(2 /**_UNUSED/, _Json_errorToString(result.a) /**/);
	var managers = {};
	var initPair = init(result.a);
	var model = initPair.a;
	var stepper = stepperBuilder(sendToApp, model);
	var ports = _Platform_setupEffects(managers, sendToApp);

	function sendToApp(msg, viewMetadata)
	{
		var pair = A2(update, msg, model);
		stepper(model = pair.a, viewMetadata);
		_Platform_enqueueEffects(managers, pair.b, subscriptions(model));
	}

	_Platform_enqueueEffects(managers, initPair.b, subscriptions(model));

	return ports ? { ports: ports } : {};
}



// TRACK PRELOADS
//
// This is used by code in elm/browser and elm/http
// to register any HTTP requests that are triggered by init.
//


var _Platform_preload;


function _Platform_registerPreload(url)
{
	_Platform_preload.add(url);
}



// EFFECT MANAGERS


var _Platform_effectManagers = {};


function _Platform_setupEffects(managers, sendToApp)
{
	var ports;

	// setup all necessary effect managers
	for (var key in _Platform_effectManagers)
	{
		var manager = _Platform_effectManagers[key];

		if (manager.a)
		{
			ports = ports || {};
			ports[key] = manager.a(key, sendToApp);
		}

		managers[key] = _Platform_instantiateManager(manager, sendToApp);
	}

	return ports;
}


function _Platform_createManager(init, onEffects, onSelfMsg, cmdMap, subMap)
{
	return {
		b: init,
		c: onEffects,
		d: onSelfMsg,
		e: cmdMap,
		f: subMap
	};
}


function _Platform_instantiateManager(info, sendToApp)
{
	var router = {
		g: sendToApp,
		h: undefined
	};

	var onEffects = info.c;
	var onSelfMsg = info.d;
	var cmdMap = info.e;
	var subMap = info.f;

	function loop(state)
	{
		return A2(_Scheduler_andThen, loop, _Scheduler_receive(function(msg)
		{
			var value = msg.a;

			if (msg.$ === 0)
			{
				return A3(onSelfMsg, router, value, state);
			}

			return cmdMap && subMap
				? A4(onEffects, router, value.i, value.j, state)
				: A3(onEffects, router, cmdMap ? value.i : value.j, state);
		}));
	}

	return router.h = _Scheduler_rawSpawn(A2(_Scheduler_andThen, loop, info.b));
}



// ROUTING


var _Platform_sendToApp = F2(function(router, msg)
{
	return _Scheduler_binding(function(callback)
	{
		router.g(msg);
		callback(_Scheduler_succeed(_Utils_Tuple0));
	});
});


var _Platform_sendToSelf = F2(function(router, msg)
{
	return A2(_Scheduler_send, router.h, {
		$: 0,
		a: msg
	});
});



// BAGS


function _Platform_leaf(home)
{
	return function(value)
	{
		return {
			$: 1,
			k: home,
			l: value
		};
	};
}


function _Platform_batch(list)
{
	return {
		$: 2,
		m: list
	};
}


var _Platform_map = F2(function(tagger, bag)
{
	return {
		$: 3,
		n: tagger,
		o: bag
	}
});



// PIPE BAGS INTO EFFECT MANAGERS
//
// Effects must be queued!
//
// Say your init contains a synchronous command, like Time.now or Time.here
//
//   - This will produce a batch of effects (FX_1)
//   - The synchronous task triggers the subsequent `update` call
//   - This will produce a batch of effects (FX_2)
//
// If we just start dispatching FX_2, subscriptions from FX_2 can be processed
// before subscriptions from FX_1. No good! Earlier versions of this code had
// this problem, leading to these reports:
//
//   https://github.com/elm/core/issues/980
//   https://github.com/elm/core/pull/981
//   https://github.com/elm/compiler/issues/1776
//
// The queue is necessary to avoid ordering issues for synchronous commands.


// Why use true/false here? Why not just check the length of the queue?
// The goal is to detect "are we currently dispatching effects?" If we
// are, we need to bail and let the ongoing while loop handle things.
//
// Now say the queue has 1 element. When we dequeue the final element,
// the queue will be empty, but we are still actively dispatching effects.
// So you could get queue jumping in a really tricky category of cases.
//
var _Platform_effectsQueue = [];
var _Platform_effectsActive = false;


function _Platform_enqueueEffects(managers, cmdBag, subBag)
{
	_Platform_effectsQueue.push({ p: managers, q: cmdBag, r: subBag });

	if (_Platform_effectsActive) return;

	_Platform_effectsActive = true;
	for (var fx; fx = _Platform_effectsQueue.shift(); )
	{
		_Platform_dispatchEffects(fx.p, fx.q, fx.r);
	}
	_Platform_effectsActive = false;
}


function _Platform_dispatchEffects(managers, cmdBag, subBag)
{
	var effectsDict = {};
	_Platform_gatherEffects(true, cmdBag, effectsDict, null);
	_Platform_gatherEffects(false, subBag, effectsDict, null);

	for (var home in managers)
	{
		_Scheduler_rawSend(managers[home], {
			$: 'fx',
			a: effectsDict[home] || { i: _List_Nil, j: _List_Nil }
		});
	}
}


function _Platform_gatherEffects(isCmd, bag, effectsDict, taggers)
{
	switch (bag.$)
	{
		case 1:
			var home = bag.k;
			var effect = _Platform_toEffect(isCmd, home, taggers, bag.l);
			effectsDict[home] = _Platform_insert(isCmd, effect, effectsDict[home]);
			return;

		case 2:
			for (var list = bag.m; list.b; list = list.b) // WHILE_CONS
			{
				_Platform_gatherEffects(isCmd, list.a, effectsDict, taggers);
			}
			return;

		case 3:
			_Platform_gatherEffects(isCmd, bag.o, effectsDict, {
				s: bag.n,
				t: taggers
			});
			return;
	}
}


function _Platform_toEffect(isCmd, home, taggers, value)
{
	function applyTaggers(x)
	{
		for (var temp = taggers; temp; temp = temp.t)
		{
			x = temp.s(x);
		}
		return x;
	}

	var map = isCmd
		? _Platform_effectManagers[home].e
		: _Platform_effectManagers[home].f;

	return A2(map, applyTaggers, value)
}


function _Platform_insert(isCmd, newEffect, effects)
{
	effects = effects || { i: _List_Nil, j: _List_Nil };

	isCmd
		? (effects.i = _List_Cons(newEffect, effects.i))
		: (effects.j = _List_Cons(newEffect, effects.j));

	return effects;
}



// PORTS


function _Platform_checkPortName(name)
{
	if (_Platform_effectManagers[name])
	{
		_Debug_crash(3, name)
	}
}



// OUTGOING PORTS


function _Platform_outgoingPort(name, converter)
{
	_Platform_checkPortName(name);
	_Platform_effectManagers[name] = {
		e: _Platform_outgoingPortMap,
		u: converter,
		a: _Platform_setupOutgoingPort
	};
	return _Platform_leaf(name);
}


var _Platform_outgoingPortMap = F2(function(tagger, value) { return value; });


function _Platform_setupOutgoingPort(name)
{
	var subs = [];
	var converter = _Platform_effectManagers[name].u;

	// CREATE MANAGER

	var init = _Process_sleep(0);

	_Platform_effectManagers[name].b = init;
	_Platform_effectManagers[name].c = F3(function(router, cmdList, state)
	{
		for ( ; cmdList.b; cmdList = cmdList.b) // WHILE_CONS
		{
			// grab a separate reference to subs in case unsubscribe is called
			var currentSubs = subs;
			var value = _Json_unwrap(converter(cmdList.a));
			for (var i = 0; i < currentSubs.length; i++)
			{
				currentSubs[i](value);
			}
		}
		return init;
	});

	// PUBLIC API

	function subscribe(callback)
	{
		subs.push(callback);
	}

	function unsubscribe(callback)
	{
		// copy subs into a new array in case unsubscribe is called within a
		// subscribed callback
		subs = subs.slice();
		var index = subs.indexOf(callback);
		if (index >= 0)
		{
			subs.splice(index, 1);
		}
	}

	return {
		subscribe: subscribe,
		unsubscribe: unsubscribe
	};
}



// INCOMING PORTS


function _Platform_incomingPort(name, converter)
{
	_Platform_checkPortName(name);
	_Platform_effectManagers[name] = {
		f: _Platform_incomingPortMap,
		u: converter,
		a: _Platform_setupIncomingPort
	};
	return _Platform_leaf(name);
}


var _Platform_incomingPortMap = F2(function(tagger, finalTagger)
{
	return function(value)
	{
		return tagger(finalTagger(value));
	};
});


function _Platform_setupIncomingPort(name, sendToApp)
{
	var subs = _List_Nil;
	var converter = _Platform_effectManagers[name].u;

	// CREATE MANAGER

	var init = _Scheduler_succeed(null);

	_Platform_effectManagers[name].b = init;
	_Platform_effectManagers[name].c = F3(function(router, subList, state)
	{
		subs = subList;
		return init;
	});

	// PUBLIC API

	function send(incomingValue)
	{
		var result = A2(_Json_run, converter, _Json_wrap(incomingValue));

		$elm$core$Result$isOk(result) || _Debug_crash(4, name, result.a);

		var value = result.a;
		for (var temp = subs; temp.b; temp = temp.b) // WHILE_CONS
		{
			sendToApp(temp.a(value));
		}
	}

	return { send: send };
}



// EXPORT ELM MODULES
//
// Have DEBUG and PROD versions so that we can (1) give nicer errors in
// debug mode and (2) not pay for the bits needed for that in prod mode.
//


function _Platform_export(exports)
{
	scope['Elm']
		? _Platform_mergeExportsProd(scope['Elm'], exports)
		: scope['Elm'] = exports;
}


function _Platform_mergeExportsProd(obj, exports)
{
	for (var name in exports)
	{
		(name in obj)
			? (name == 'init')
				? _Debug_crash(6)
				: _Platform_mergeExportsProd(obj[name], exports[name])
			: (obj[name] = exports[name]);
	}
}


function _Platform_export_UNUSED(exports)
{
	scope['Elm']
		? _Platform_mergeExportsDebug('Elm', scope['Elm'], exports)
		: scope['Elm'] = exports;
}


function _Platform_mergeExportsDebug(moduleName, obj, exports)
{
	for (var name in exports)
	{
		(name in obj)
			? (name == 'init')
				? _Debug_crash(6, moduleName)
				: _Platform_mergeExportsDebug(moduleName + '.' + name, obj[name], exports[name])
			: (obj[name] = exports[name]);
	}
}




// HELPERS


var _VirtualDom_divertHrefToApp;

var _VirtualDom_doc = typeof document !== 'undefined' ? document : {};


function _VirtualDom_appendChild(parent, child)
{
	parent.appendChild(child);
}

var _VirtualDom_init = F4(function(virtualNode, flagDecoder, debugMetadata, args)
{
	// NOTE: this function needs _Platform_export available to work

	/**/
	var node = args['node'];
	//*/
	/**_UNUSED/
	var node = args && args['node'] ? args['node'] : _Debug_crash(0);
	//*/

	node.parentNode.replaceChild(
		_VirtualDom_render(virtualNode, function() {}),
		node
	);

	return {};
});



// TEXT


function _VirtualDom_text(string)
{
	return {
		$: 0,
		a: string
	};
}



// NODE


var _VirtualDom_nodeNS = F2(function(namespace, tag)
{
	return F2(function(factList, kidList)
	{
		for (var kids = [], descendantsCount = 0; kidList.b; kidList = kidList.b) // WHILE_CONS
		{
			var kid = kidList.a;
			descendantsCount += (kid.b || 0);
			kids.push(kid);
		}
		descendantsCount += kids.length;

		return {
			$: 1,
			c: tag,
			d: _VirtualDom_organizeFacts(factList),
			e: kids,
			f: namespace,
			b: descendantsCount
		};
	});
});


var _VirtualDom_node = _VirtualDom_nodeNS(undefined);



// KEYED NODE


var _VirtualDom_keyedNodeNS = F2(function(namespace, tag)
{
	return F2(function(factList, kidList)
	{
		for (var kids = [], descendantsCount = 0; kidList.b; kidList = kidList.b) // WHILE_CONS
		{
			var kid = kidList.a;
			descendantsCount += (kid.b.b || 0);
			kids.push(kid);
		}
		descendantsCount += kids.length;

		return {
			$: 2,
			c: tag,
			d: _VirtualDom_organizeFacts(factList),
			e: kids,
			f: namespace,
			b: descendantsCount
		};
	});
});


var _VirtualDom_keyedNode = _VirtualDom_keyedNodeNS(undefined);



// CUSTOM


function _VirtualDom_custom(factList, model, render, diff)
{
	return {
		$: 3,
		d: _VirtualDom_organizeFacts(factList),
		g: model,
		h: render,
		i: diff
	};
}



// MAP


var _VirtualDom_map = F2(function(tagger, node)
{
	return {
		$: 4,
		j: tagger,
		k: node,
		b: 1 + (node.b || 0)
	};
});



// LAZY


function _VirtualDom_thunk(refs, thunk)
{
	return {
		$: 5,
		l: refs,
		m: thunk,
		k: undefined
	};
}

var _VirtualDom_lazy = F2(function(func, a)
{
	return _VirtualDom_thunk([func, a], function() {
		return func(a);
	});
});

var _VirtualDom_lazy2 = F3(function(func, a, b)
{
	return _VirtualDom_thunk([func, a, b], function() {
		return A2(func, a, b);
	});
});

var _VirtualDom_lazy3 = F4(function(func, a, b, c)
{
	return _VirtualDom_thunk([func, a, b, c], function() {
		return A3(func, a, b, c);
	});
});

var _VirtualDom_lazy4 = F5(function(func, a, b, c, d)
{
	return _VirtualDom_thunk([func, a, b, c, d], function() {
		return A4(func, a, b, c, d);
	});
});

var _VirtualDom_lazy5 = F6(function(func, a, b, c, d, e)
{
	return _VirtualDom_thunk([func, a, b, c, d, e], function() {
		return A5(func, a, b, c, d, e);
	});
});

var _VirtualDom_lazy6 = F7(function(func, a, b, c, d, e, f)
{
	return _VirtualDom_thunk([func, a, b, c, d, e, f], function() {
		return A6(func, a, b, c, d, e, f);
	});
});

var _VirtualDom_lazy7 = F8(function(func, a, b, c, d, e, f, g)
{
	return _VirtualDom_thunk([func, a, b, c, d, e, f, g], function() {
		return A7(func, a, b, c, d, e, f, g);
	});
});

var _VirtualDom_lazy8 = F9(function(func, a, b, c, d, e, f, g, h)
{
	return _VirtualDom_thunk([func, a, b, c, d, e, f, g, h], function() {
		return A8(func, a, b, c, d, e, f, g, h);
	});
});



// FACTS


var _VirtualDom_on = F2(function(key, handler)
{
	return {
		$: 'a0',
		n: key,
		o: handler
	};
});
var _VirtualDom_style = F2(function(key, value)
{
	return {
		$: 'a1',
		n: key,
		o: value
	};
});
var _VirtualDom_property = F2(function(key, value)
{
	return {
		$: 'a2',
		n: key,
		o: value
	};
});
var _VirtualDom_attribute = F2(function(key, value)
{
	return {
		$: 'a3',
		n: key,
		o: value
	};
});
var _VirtualDom_attributeNS = F3(function(namespace, key, value)
{
	return {
		$: 'a4',
		n: key,
		o: { f: namespace, o: value }
	};
});



// XSS ATTACK VECTOR CHECKS
//
// For some reason, tabs can appear in href protocols and it still works.
// So '\tjava\tSCRIPT:alert("!!!")' and 'javascript:alert("!!!")' are the same
// in practice. That is why _VirtualDom_RE_js and _VirtualDom_RE_js_html look
// so freaky.
//
// Pulling the regular expressions out to the top level gives a slight speed
// boost in small benchmarks (4-10%) but hoisting values to reduce allocation
// can be unpredictable in large programs where JIT may have a harder time with
// functions are not fully self-contained. The benefit is more that the js and
// js_html ones are so weird that I prefer to see them near each other.


var _VirtualDom_RE_script = /(^|:)script$/i;
var _VirtualDom_RE_on_formAction = /^(on|formAction$)/i;
var _VirtualDom_RE_js = /^[\0-\x20\s]*j\s*a\s*v\s*a\s*s\s*c\s*r\s*i\s*p\s*t\s*:/i;
var _VirtualDom_RE_js_html = /^[\0-\x20\s]*(j\s*a\s*v\s*a\s*s\s*c\s*r\s*i\s*p\s*t\s*:|d\s*a\s*t\s*a\s*:\s*t\s*e\s*x\s*t\s*\/\s*h\s*t\s*m\s*l\s*(,|;))/i;


function _VirtualDom_noScript(tag)
{
	return _VirtualDom_RE_script.test(tag) ? 'p' : tag;
}

function _VirtualDom_noOnOrFormAction(key)
{
	return _VirtualDom_RE_on_formAction.test(key) ? 'data-' + key : key;
}

function _VirtualDom_noInnerHtmlOrFormAction(key)
{
	return key == 'innerHTML' || key == 'outerHTML' || key == 'formAction' || key == '\x5F_proto_\x5F' ? 'data-' + key : key;
}

function _VirtualDom_noJavaScriptUri(value)
{
	return _VirtualDom_RE_js.test(value)
		? /**/''//*//**_UNUSED/'javascript:alert("This is an XSS vector. Please use ports or web components instead.")'//*/
		: value;
}

function _VirtualDom_noJavaScriptOrHtmlUri(value)
{
	return _VirtualDom_RE_js_html.test(value)
		? /**/''//*//**_UNUSED/'javascript:alert("This is an XSS vector. Please use ports or web components instead.")'//*/
		: value;
}

function _VirtualDom_noJavaScriptOrHtmlJson(value)
{
	return (
		(typeof _Json_unwrap(value) === 'string' && _VirtualDom_RE_js_html.test(_Json_unwrap(value)))
		||
		(Array.isArray(_Json_unwrap(value)) && _VirtualDom_RE_js_html.test(String(_Json_unwrap(value))))
	)
		? _Json_wrap(
			/**/''//*//**_UNUSED/'javascript:alert("This is an XSS vector. Please use ports or web components instead.")'//*/
		) : value;
}



// MAP FACTS


var _VirtualDom_mapAttribute = F2(function(func, attr)
{
	return (attr.$ === 'a0')
		? A2(_VirtualDom_on, attr.n, _VirtualDom_mapHandler(func, attr.o))
		: attr;
});

function _VirtualDom_mapHandler(func, handler)
{
	var tag = $elm$virtual_dom$VirtualDom$toHandlerInt(handler);

	// 0 = Normal
	// 1 = MayStopPropagation
	// 2 = MayPreventDefault
	// 3 = Custom

	return {
		$: handler.$,
		a:
			!tag
				? A2($elm$json$Json$Decode$map, func, handler.a)
				:
			A3($elm$json$Json$Decode$map2,
				tag < 3
					? _VirtualDom_mapEventTuple
					: _VirtualDom_mapEventRecord,
				$elm$json$Json$Decode$succeed(func),
				handler.a
			)
	};
}

var _VirtualDom_mapEventTuple = F2(function(func, tuple)
{
	return _Utils_Tuple2(func(tuple.a), tuple.b);
});

var _VirtualDom_mapEventRecord = F2(function(func, record)
{
	return {
		ar: func(record.ar),
		cn: record.cn,
		b9: record.b9
	}
});



// ORGANIZE FACTS


function _VirtualDom_organizeFacts(factList)
{
	for (var facts = {}; factList.b; factList = factList.b) // WHILE_CONS
	{
		var entry = factList.a;

		var tag = entry.$;
		var key = entry.n;
		var value = entry.o;

		if (tag === 'a2')
		{
			(key === 'className')
				? _VirtualDom_addClass(facts, key, _Json_unwrap(value))
				: facts[key] = _Json_unwrap(value);

			continue;
		}

		var subFacts = facts[tag] || (facts[tag] = {});
		(tag === 'a3' && key === 'class')
			? _VirtualDom_addClass(subFacts, key, value)
			: subFacts[key] = value;
	}

	return facts;
}

function _VirtualDom_addClass(object, key, newClass)
{
	var classes = object[key];
	object[key] = classes ? classes + ' ' + newClass : newClass;
}



// RENDER


function _VirtualDom_render(vNode, eventNode)
{
	var tag = vNode.$;

	if (tag === 5)
	{
		return _VirtualDom_render(vNode.k || (vNode.k = vNode.m()), eventNode);
	}

	if (tag === 0)
	{
		return _VirtualDom_doc.createTextNode(vNode.a);
	}

	if (tag === 4)
	{
		var subNode = vNode.k;
		var tagger = vNode.j;

		while (subNode.$ === 4)
		{
			typeof tagger !== 'object'
				? tagger = [tagger, subNode.j]
				: tagger.push(subNode.j);

			subNode = subNode.k;
		}

		var subEventRoot = { j: tagger, p: eventNode };
		var domNode = _VirtualDom_render(subNode, subEventRoot);
		domNode.elm_event_node_ref = subEventRoot;
		return domNode;
	}

	if (tag === 3)
	{
		var domNode = vNode.h(vNode.g);
		_VirtualDom_applyFacts(domNode, eventNode, vNode.d);
		return domNode;
	}

	// at this point `tag` must be 1 or 2

	var domNode = vNode.f
		? _VirtualDom_doc.createElementNS(vNode.f, vNode.c)
		: _VirtualDom_doc.createElement(vNode.c);

	if (_VirtualDom_divertHrefToApp && vNode.c == 'a')
	{
		domNode.addEventListener('click', _VirtualDom_divertHrefToApp(domNode));
	}

	_VirtualDom_applyFacts(domNode, eventNode, vNode.d);

	for (var kids = vNode.e, i = 0; i < kids.length; i++)
	{
		_VirtualDom_appendChild(domNode, _VirtualDom_render(tag === 1 ? kids[i] : kids[i].b, eventNode));
	}

	return domNode;
}



// APPLY FACTS


function _VirtualDom_applyFacts(domNode, eventNode, facts)
{
	for (var key in facts)
	{
		var value = facts[key];

		key === 'a1'
			? _VirtualDom_applyStyles(domNode, value)
			:
		key === 'a0'
			? _VirtualDom_applyEvents(domNode, eventNode, value)
			:
		key === 'a3'
			? _VirtualDom_applyAttrs(domNode, value)
			:
		key === 'a4'
			? _VirtualDom_applyAttrsNS(domNode, value)
			:
		((key !== 'value' && key !== 'checked') || domNode[key] !== value) && (domNode[key] = value);
	}
}



// APPLY STYLES


function _VirtualDom_applyStyles(domNode, styles)
{
	var domNodeStyle = domNode.style;

	for (var key in styles)
	{
		domNodeStyle[key] = styles[key];
	}
}



// APPLY ATTRS


function _VirtualDom_applyAttrs(domNode, attrs)
{
	for (var key in attrs)
	{
		var value = attrs[key];
		typeof value !== 'undefined'
			? domNode.setAttribute(key, value)
			: domNode.removeAttribute(key);
	}
}



// APPLY NAMESPACED ATTRS


function _VirtualDom_applyAttrsNS(domNode, nsAttrs)
{
	for (var key in nsAttrs)
	{
		var pair = nsAttrs[key];
		var namespace = pair.f;
		var value = pair.o;

		typeof value !== 'undefined'
			? domNode.setAttributeNS(namespace, key, value)
			: domNode.removeAttributeNS(namespace, key);
	}
}



// APPLY EVENTS


function _VirtualDom_applyEvents(domNode, eventNode, events)
{
	var allCallbacks = domNode.elmFs || (domNode.elmFs = {});

	for (var key in events)
	{
		var newHandler = events[key];
		var oldCallback = allCallbacks[key];

		if (!newHandler)
		{
			domNode.removeEventListener(key, oldCallback);
			allCallbacks[key] = undefined;
			continue;
		}

		if (oldCallback)
		{
			var oldHandler = oldCallback.q;
			if (oldHandler.$ === newHandler.$)
			{
				oldCallback.q = newHandler;
				continue;
			}
			domNode.removeEventListener(key, oldCallback);
		}

		oldCallback = _VirtualDom_makeCallback(eventNode, newHandler);
		domNode.addEventListener(key, oldCallback,
			_VirtualDom_passiveSupported
			&& { passive: $elm$virtual_dom$VirtualDom$toHandlerInt(newHandler) < 2 }
		);
		allCallbacks[key] = oldCallback;
	}
}



// PASSIVE EVENTS


var _VirtualDom_passiveSupported;

try
{
	window.addEventListener('t', null, Object.defineProperty({}, 'passive', {
		get: function() { _VirtualDom_passiveSupported = true; }
	}));
}
catch(e) {}



// EVENT HANDLERS


function _VirtualDom_makeCallback(eventNode, initialHandler)
{
	function callback(event)
	{
		var handler = callback.q;
		var result = _Json_runHelp(handler.a, event);

		if (!$elm$core$Result$isOk(result))
		{
			return;
		}

		var tag = $elm$virtual_dom$VirtualDom$toHandlerInt(handler);

		// 0 = Normal
		// 1 = MayStopPropagation
		// 2 = MayPreventDefault
		// 3 = Custom

		var value = result.a;
		var message = !tag ? value : tag < 3 ? value.a : value.ar;
		var stopPropagation = tag == 1 ? value.b : tag == 3 && value.cn;
		var currentEventNode = (
			stopPropagation && event.stopPropagation(),
			(tag == 2 ? value.b : tag == 3 && value.b9) && event.preventDefault(),
			eventNode
		);
		var tagger;
		var i;
		while (tagger = currentEventNode.j)
		{
			if (typeof tagger == 'function')
			{
				message = tagger(message);
			}
			else
			{
				for (var i = tagger.length; i--; )
				{
					message = tagger[i](message);
				}
			}
			currentEventNode = currentEventNode.p;
		}
		currentEventNode(message, stopPropagation); // stopPropagation implies isSync
	}

	callback.q = initialHandler;

	return callback;
}

function _VirtualDom_equalEvents(x, y)
{
	return x.$ == y.$ && _Json_equality(x.a, y.a);
}



// DIFF


// TODO: Should we do patches like in iOS?
//
// type Patch
//   = At Int Patch
//   | Batch (List Patch)
//   | Change ...
//
// How could it not be better?
//
function _VirtualDom_diff(x, y)
{
	var patches = [];
	_VirtualDom_diffHelp(x, y, patches, 0);
	return patches;
}


function _VirtualDom_pushPatch(patches, type, index, data)
{
	var patch = {
		$: type,
		r: index,
		s: data,
		t: undefined,
		u: undefined
	};
	patches.push(patch);
	return patch;
}


function _VirtualDom_diffHelp(x, y, patches, index)
{
	if (x === y)
	{
		return;
	}

	var xType = x.$;
	var yType = y.$;

	// Bail if you run into different types of nodes. Implies that the
	// structure has changed significantly and it's not worth a diff.
	if (xType !== yType)
	{
		if (xType === 1 && yType === 2)
		{
			y = _VirtualDom_dekey(y);
			yType = 1;
		}
		else
		{
			_VirtualDom_pushPatch(patches, 0, index, y);
			return;
		}
	}

	// Now we know that both nodes are the same $.
	switch (yType)
	{
		case 5:
			var xRefs = x.l;
			var yRefs = y.l;
			var i = xRefs.length;
			var same = i === yRefs.length;
			while (same && i--)
			{
				same = xRefs[i] === yRefs[i];
			}
			if (same)
			{
				y.k = x.k;
				return;
			}
			y.k = y.m();
			var subPatches = [];
			_VirtualDom_diffHelp(x.k, y.k, subPatches, 0);
			subPatches.length > 0 && _VirtualDom_pushPatch(patches, 1, index, subPatches);
			return;

		case 4:
			// gather nested taggers
			var xTaggers = x.j;
			var yTaggers = y.j;
			var nesting = false;

			var xSubNode = x.k;
			while (xSubNode.$ === 4)
			{
				nesting = true;

				typeof xTaggers !== 'object'
					? xTaggers = [xTaggers, xSubNode.j]
					: xTaggers.push(xSubNode.j);

				xSubNode = xSubNode.k;
			}

			var ySubNode = y.k;
			while (ySubNode.$ === 4)
			{
				nesting = true;

				typeof yTaggers !== 'object'
					? yTaggers = [yTaggers, ySubNode.j]
					: yTaggers.push(ySubNode.j);

				ySubNode = ySubNode.k;
			}

			// Just bail if different numbers of taggers. This implies the
			// structure of the virtual DOM has changed.
			if (nesting && xTaggers.length !== yTaggers.length)
			{
				_VirtualDom_pushPatch(patches, 0, index, y);
				return;
			}

			// check if taggers are "the same"
			if (nesting ? !_VirtualDom_pairwiseRefEqual(xTaggers, yTaggers) : xTaggers !== yTaggers)
			{
				_VirtualDom_pushPatch(patches, 2, index, yTaggers);
			}

			// diff everything below the taggers
			_VirtualDom_diffHelp(xSubNode, ySubNode, patches, index + 1);
			return;

		case 0:
			if (x.a !== y.a)
			{
				_VirtualDom_pushPatch(patches, 3, index, y.a);
			}
			return;

		case 1:
			_VirtualDom_diffNodes(x, y, patches, index, _VirtualDom_diffKids);
			return;

		case 2:
			_VirtualDom_diffNodes(x, y, patches, index, _VirtualDom_diffKeyedKids);
			return;

		case 3:
			if (x.h !== y.h)
			{
				_VirtualDom_pushPatch(patches, 0, index, y);
				return;
			}

			var factsDiff = _VirtualDom_diffFacts(x.d, y.d);
			factsDiff && _VirtualDom_pushPatch(patches, 4, index, factsDiff);

			var patch = y.i(x.g, y.g);
			patch && _VirtualDom_pushPatch(patches, 5, index, patch);

			return;
	}
}

// assumes the incoming arrays are the same length
function _VirtualDom_pairwiseRefEqual(as, bs)
{
	for (var i = 0; i < as.length; i++)
	{
		if (as[i] !== bs[i])
		{
			return false;
		}
	}

	return true;
}

function _VirtualDom_diffNodes(x, y, patches, index, diffKids)
{
	// Bail if obvious indicators have changed. Implies more serious
	// structural changes such that it's not worth it to diff.
	if (x.c !== y.c || x.f !== y.f)
	{
		_VirtualDom_pushPatch(patches, 0, index, y);
		return;
	}

	var factsDiff = _VirtualDom_diffFacts(x.d, y.d);
	factsDiff && _VirtualDom_pushPatch(patches, 4, index, factsDiff);

	diffKids(x, y, patches, index);
}



// DIFF FACTS


// TODO Instead of creating a new diff object, it's possible to just test if
// there *is* a diff. During the actual patch, do the diff again and make the
// modifications directly. This way, there's no new allocations. Worth it?
function _VirtualDom_diffFacts(x, y, category)
{
	var diff;

	// look for changes and removals
	for (var xKey in x)
	{
		if (xKey === 'a1' || xKey === 'a0' || xKey === 'a3' || xKey === 'a4')
		{
			var subDiff = _VirtualDom_diffFacts(x[xKey], y[xKey] || {}, xKey);
			if (subDiff)
			{
				diff = diff || {};
				diff[xKey] = subDiff;
			}
			continue;
		}

		// remove if not in the new facts
		if (!(xKey in y))
		{
			diff = diff || {};
			diff[xKey] =
				!category
					? (typeof x[xKey] === 'string' ? '' : null)
					:
				(category === 'a1')
					? ''
					:
				(category === 'a0' || category === 'a3')
					? undefined
					:
				{ f: x[xKey].f, o: undefined };

			continue;
		}

		var xValue = x[xKey];
		var yValue = y[xKey];

		// reference equal, so don't worry about it
		if (xValue === yValue && xKey !== 'value' && xKey !== 'checked'
			|| category === 'a0' && _VirtualDom_equalEvents(xValue, yValue))
		{
			continue;
		}

		diff = diff || {};
		diff[xKey] = yValue;
	}

	// add new stuff
	for (var yKey in y)
	{
		if (!(yKey in x))
		{
			diff = diff || {};
			diff[yKey] = y[yKey];
		}
	}

	return diff;
}



// DIFF KIDS


function _VirtualDom_diffKids(xParent, yParent, patches, index)
{
	var xKids = xParent.e;
	var yKids = yParent.e;

	var xLen = xKids.length;
	var yLen = yKids.length;

	// FIGURE OUT IF THERE ARE INSERTS OR REMOVALS

	if (xLen > yLen)
	{
		_VirtualDom_pushPatch(patches, 6, index, {
			v: yLen,
			i: xLen - yLen
		});
	}
	else if (xLen < yLen)
	{
		_VirtualDom_pushPatch(patches, 7, index, {
			v: xLen,
			e: yKids
		});
	}

	// PAIRWISE DIFF EVERYTHING ELSE

	for (var minLen = xLen < yLen ? xLen : yLen, i = 0; i < minLen; i++)
	{
		var xKid = xKids[i];
		_VirtualDom_diffHelp(xKid, yKids[i], patches, ++index);
		index += xKid.b || 0;
	}
}



// KEYED DIFF


function _VirtualDom_diffKeyedKids(xParent, yParent, patches, rootIndex)
{
	var localPatches = [];

	var changes = {}; // Dict String Entry
	var inserts = []; // Array { index : Int, entry : Entry }
	// type Entry = { tag : String, vnode : VNode, index : Int, data : _ }

	var xKids = xParent.e;
	var yKids = yParent.e;
	var xLen = xKids.length;
	var yLen = yKids.length;
	var xIndex = 0;
	var yIndex = 0;

	var index = rootIndex;

	while (xIndex < xLen && yIndex < yLen)
	{
		var x = xKids[xIndex];
		var y = yKids[yIndex];

		var xKey = x.a;
		var yKey = y.a;
		var xNode = x.b;
		var yNode = y.b;

		var newMatch = undefined;
		var oldMatch = undefined;

		// check if keys match

		if (xKey === yKey)
		{
			index++;
			_VirtualDom_diffHelp(xNode, yNode, localPatches, index);
			index += xNode.b || 0;

			xIndex++;
			yIndex++;
			continue;
		}

		// look ahead 1 to detect insertions and removals.

		var xNext = xKids[xIndex + 1];
		var yNext = yKids[yIndex + 1];

		if (xNext)
		{
			var xNextKey = xNext.a;
			var xNextNode = xNext.b;
			oldMatch = yKey === xNextKey;
		}

		if (yNext)
		{
			var yNextKey = yNext.a;
			var yNextNode = yNext.b;
			newMatch = xKey === yNextKey;
		}


		// swap x and y
		if (newMatch && oldMatch)
		{
			index++;
			_VirtualDom_diffHelp(xNode, yNextNode, localPatches, index);
			_VirtualDom_insertNode(changes, localPatches, xKey, yNode, yIndex, inserts);
			index += xNode.b || 0;

			index++;
			_VirtualDom_removeNode(changes, localPatches, xKey, xNextNode, index);
			index += xNextNode.b || 0;

			xIndex += 2;
			yIndex += 2;
			continue;
		}

		// insert y
		if (newMatch)
		{
			index++;
			_VirtualDom_insertNode(changes, localPatches, yKey, yNode, yIndex, inserts);
			_VirtualDom_diffHelp(xNode, yNextNode, localPatches, index);
			index += xNode.b || 0;

			xIndex += 1;
			yIndex += 2;
			continue;
		}

		// remove x
		if (oldMatch)
		{
			index++;
			_VirtualDom_removeNode(changes, localPatches, xKey, xNode, index);
			index += xNode.b || 0;

			index++;
			_VirtualDom_diffHelp(xNextNode, yNode, localPatches, index);
			index += xNextNode.b || 0;

			xIndex += 2;
			yIndex += 1;
			continue;
		}

		// remove x, insert y
		if (xNext && xNextKey === yNextKey)
		{
			index++;
			_VirtualDom_removeNode(changes, localPatches, xKey, xNode, index);
			_VirtualDom_insertNode(changes, localPatches, yKey, yNode, yIndex, inserts);
			index += xNode.b || 0;

			index++;
			_VirtualDom_diffHelp(xNextNode, yNextNode, localPatches, index);
			index += xNextNode.b || 0;

			xIndex += 2;
			yIndex += 2;
			continue;
		}

		break;
	}

	// eat up any remaining nodes with removeNode and insertNode

	while (xIndex < xLen)
	{
		index++;
		var x = xKids[xIndex];
		var xNode = x.b;
		_VirtualDom_removeNode(changes, localPatches, x.a, xNode, index);
		index += xNode.b || 0;
		xIndex++;
	}

	while (yIndex < yLen)
	{
		var endInserts = endInserts || [];
		var y = yKids[yIndex];
		_VirtualDom_insertNode(changes, localPatches, y.a, y.b, undefined, endInserts);
		yIndex++;
	}

	if (localPatches.length > 0 || inserts.length > 0 || endInserts)
	{
		_VirtualDom_pushPatch(patches, 8, rootIndex, {
			w: localPatches,
			x: inserts,
			y: endInserts
		});
	}
}



// CHANGES FROM KEYED DIFF


var _VirtualDom_POSTFIX = '_elmW6BL';


function _VirtualDom_insertNode(changes, localPatches, key, vnode, yIndex, inserts)
{
	var entry = changes[key];

	// never seen this key before
	if (!entry)
	{
		entry = {
			c: 0,
			z: vnode,
			r: yIndex,
			s: undefined
		};

		inserts.push({ r: yIndex, A: entry });
		changes[key] = entry;

		return;
	}

	// this key was removed earlier, a match!
	if (entry.c === 1)
	{
		inserts.push({ r: yIndex, A: entry });

		entry.c = 2;
		var subPatches = [];
		_VirtualDom_diffHelp(entry.z, vnode, subPatches, entry.r);
		entry.r = yIndex;
		entry.s.s = {
			w: subPatches,
			A: entry
		};

		return;
	}

	// this key has already been inserted or moved, a duplicate!
	_VirtualDom_insertNode(changes, localPatches, key + _VirtualDom_POSTFIX, vnode, yIndex, inserts);
}


function _VirtualDom_removeNode(changes, localPatches, key, vnode, index)
{
	var entry = changes[key];

	// never seen this key before
	if (!entry)
	{
		var patch = _VirtualDom_pushPatch(localPatches, 9, index, undefined);

		changes[key] = {
			c: 1,
			z: vnode,
			r: index,
			s: patch
		};

		return;
	}

	// this key was inserted earlier, a match!
	if (entry.c === 0)
	{
		entry.c = 2;
		var subPatches = [];
		_VirtualDom_diffHelp(vnode, entry.z, subPatches, index);

		_VirtualDom_pushPatch(localPatches, 9, index, {
			w: subPatches,
			A: entry
		});

		return;
	}

	// this key has already been removed or moved, a duplicate!
	_VirtualDom_removeNode(changes, localPatches, key + _VirtualDom_POSTFIX, vnode, index);
}



// ADD DOM NODES
//
// Each DOM node has an "index" assigned in order of traversal. It is important
// to minimize our crawl over the actual DOM, so these indexes (along with the
// descendantsCount of virtual nodes) let us skip touching entire subtrees of
// the DOM if we know there are no patches there.


function _VirtualDom_addDomNodes(domNode, vNode, patches, eventNode)
{
	_VirtualDom_addDomNodesHelp(domNode, vNode, patches, 0, 0, vNode.b, eventNode);
}


// assumes `patches` is non-empty and indexes increase monotonically.
function _VirtualDom_addDomNodesHelp(domNode, vNode, patches, i, low, high, eventNode)
{
	var patch = patches[i];
	var index = patch.r;

	while (index === low)
	{
		var patchType = patch.$;

		if (patchType === 1)
		{
			_VirtualDom_addDomNodes(domNode, vNode.k, patch.s, eventNode);
		}
		else if (patchType === 8)
		{
			patch.t = domNode;
			patch.u = eventNode;

			var subPatches = patch.s.w;
			if (subPatches.length > 0)
			{
				_VirtualDom_addDomNodesHelp(domNode, vNode, subPatches, 0, low, high, eventNode);
			}
		}
		else if (patchType === 9)
		{
			patch.t = domNode;
			patch.u = eventNode;

			var data = patch.s;
			if (data)
			{
				data.A.s = domNode;
				var subPatches = data.w;
				if (subPatches.length > 0)
				{
					_VirtualDom_addDomNodesHelp(domNode, vNode, subPatches, 0, low, high, eventNode);
				}
			}
		}
		else
		{
			patch.t = domNode;
			patch.u = eventNode;
		}

		i++;

		if (!(patch = patches[i]) || (index = patch.r) > high)
		{
			return i;
		}
	}

	var tag = vNode.$;

	if (tag === 4)
	{
		var subNode = vNode.k;

		while (subNode.$ === 4)
		{
			subNode = subNode.k;
		}

		return _VirtualDom_addDomNodesHelp(domNode, subNode, patches, i, low + 1, high, domNode.elm_event_node_ref);
	}

	// tag must be 1 or 2 at this point

	var vKids = vNode.e;
	var childNodes = domNode.childNodes;
	for (var j = 0; j < vKids.length; j++)
	{
		low++;
		var vKid = tag === 1 ? vKids[j] : vKids[j].b;
		var nextLow = low + (vKid.b || 0);
		if (low <= index && index <= nextLow)
		{
			i = _VirtualDom_addDomNodesHelp(childNodes[j], vKid, patches, i, low, nextLow, eventNode);
			if (!(patch = patches[i]) || (index = patch.r) > high)
			{
				return i;
			}
		}
		low = nextLow;
	}
	return i;
}



// APPLY PATCHES


function _VirtualDom_applyPatches(rootDomNode, oldVirtualNode, patches, eventNode)
{
	if (patches.length === 0)
	{
		return rootDomNode;
	}

	_VirtualDom_addDomNodes(rootDomNode, oldVirtualNode, patches, eventNode);
	return _VirtualDom_applyPatchesHelp(rootDomNode, patches);
}

function _VirtualDom_applyPatchesHelp(rootDomNode, patches)
{
	for (var i = 0; i < patches.length; i++)
	{
		var patch = patches[i];
		var localDomNode = patch.t
		var newNode = _VirtualDom_applyPatch(localDomNode, patch);
		if (localDomNode === rootDomNode)
		{
			rootDomNode = newNode;
		}
	}
	return rootDomNode;
}

function _VirtualDom_applyPatch(domNode, patch)
{
	switch (patch.$)
	{
		case 0:
			return _VirtualDom_applyPatchRedraw(domNode, patch.s, patch.u);

		case 4:
			_VirtualDom_applyFacts(domNode, patch.u, patch.s);
			return domNode;

		case 3:
			domNode.replaceData(0, domNode.length, patch.s);
			return domNode;

		case 1:
			return _VirtualDom_applyPatchesHelp(domNode, patch.s);

		case 2:
			if (domNode.elm_event_node_ref)
			{
				domNode.elm_event_node_ref.j = patch.s;
			}
			else
			{
				domNode.elm_event_node_ref = { j: patch.s, p: patch.u };
			}
			return domNode;

		case 6:
			var data = patch.s;
			for (var i = 0; i < data.i; i++)
			{
				domNode.removeChild(domNode.childNodes[data.v]);
			}
			return domNode;

		case 7:
			var data = patch.s;
			var kids = data.e;
			var i = data.v;
			var theEnd = domNode.childNodes[i];
			for (; i < kids.length; i++)
			{
				domNode.insertBefore(_VirtualDom_render(kids[i], patch.u), theEnd);
			}
			return domNode;

		case 9:
			var data = patch.s;
			if (!data)
			{
				domNode.parentNode.removeChild(domNode);
				return domNode;
			}
			var entry = data.A;
			if (typeof entry.r !== 'undefined')
			{
				domNode.parentNode.removeChild(domNode);
			}
			entry.s = _VirtualDom_applyPatchesHelp(domNode, data.w);
			return domNode;

		case 8:
			return _VirtualDom_applyPatchReorder(domNode, patch);

		case 5:
			return patch.s(domNode);

		default:
			_Debug_crash(10); // 'Ran into an unknown patch!'
	}
}


function _VirtualDom_applyPatchRedraw(domNode, vNode, eventNode)
{
	var parentNode = domNode.parentNode;
	var newNode = _VirtualDom_render(vNode, eventNode);

	if (!newNode.elm_event_node_ref)
	{
		newNode.elm_event_node_ref = domNode.elm_event_node_ref;
	}

	if (parentNode && newNode !== domNode)
	{
		parentNode.replaceChild(newNode, domNode);
	}
	return newNode;
}


function _VirtualDom_applyPatchReorder(domNode, patch)
{
	var data = patch.s;

	// remove end inserts
	var frag = _VirtualDom_applyPatchReorderEndInsertsHelp(data.y, patch);

	// removals
	domNode = _VirtualDom_applyPatchesHelp(domNode, data.w);

	// inserts
	var inserts = data.x;
	for (var i = 0; i < inserts.length; i++)
	{
		var insert = inserts[i];
		var entry = insert.A;
		var node = entry.c === 2
			? entry.s
			: _VirtualDom_render(entry.z, patch.u);
		domNode.insertBefore(node, domNode.childNodes[insert.r]);
	}

	// add end inserts
	if (frag)
	{
		_VirtualDom_appendChild(domNode, frag);
	}

	return domNode;
}


function _VirtualDom_applyPatchReorderEndInsertsHelp(endInserts, patch)
{
	if (!endInserts)
	{
		return;
	}

	var frag = _VirtualDom_doc.createDocumentFragment();
	for (var i = 0; i < endInserts.length; i++)
	{
		var insert = endInserts[i];
		var entry = insert.A;
		_VirtualDom_appendChild(frag, entry.c === 2
			? entry.s
			: _VirtualDom_render(entry.z, patch.u)
		);
	}
	return frag;
}


function _VirtualDom_virtualize(node)
{
	// TEXT NODES

	if (node.nodeType === 3)
	{
		return _VirtualDom_text(node.textContent);
	}


	// WEIRD NODES

	if (node.nodeType !== 1)
	{
		return _VirtualDom_text('');
	}


	// ELEMENT NODES

	var attrList = _List_Nil;
	var attrs = node.attributes;
	for (var i = attrs.length; i--; )
	{
		var attr = attrs[i];
		var name = attr.name;
		var value = attr.value;
		attrList = _List_Cons( A2(_VirtualDom_attribute, name, value), attrList );
	}

	var tag = node.tagName.toLowerCase();
	var kidList = _List_Nil;
	var kids = node.childNodes;

	for (var i = kids.length; i--; )
	{
		kidList = _List_Cons(_VirtualDom_virtualize(kids[i]), kidList);
	}
	return A3(_VirtualDom_node, tag, attrList, kidList);
}

function _VirtualDom_dekey(keyedNode)
{
	var keyedKids = keyedNode.e;
	var len = keyedKids.length;
	var kids = new Array(len);
	for (var i = 0; i < len; i++)
	{
		kids[i] = keyedKids[i].b;
	}

	return {
		$: 1,
		c: keyedNode.c,
		d: keyedNode.d,
		e: kids,
		f: keyedNode.f,
		b: keyedNode.b
	};
}




// ELEMENT


var _Debugger_element;

var _Browser_element = _Debugger_element || F4(function(impl, flagDecoder, debugMetadata, args)
{
	return _Platform_initialize(
		flagDecoder,
		args,
		impl.hj,
		impl.kR,
		impl.kl,
		function(sendToApp, initialModel) {
			var view = impl.kV;
			/**/
			var domNode = args['node'];
			//*/
			/**_UNUSED/
			var domNode = args && args['node'] ? args['node'] : _Debug_crash(0);
			//*/
			var currNode = _VirtualDom_virtualize(domNode);

			return _Browser_makeAnimator(initialModel, function(model)
			{
				var nextNode = view(model);
				var patches = _VirtualDom_diff(currNode, nextNode);
				domNode = _VirtualDom_applyPatches(domNode, currNode, patches, sendToApp);
				currNode = nextNode;
			});
		}
	);
});



// DOCUMENT


var _Debugger_document;

var _Browser_document = _Debugger_document || F4(function(impl, flagDecoder, debugMetadata, args)
{
	return _Platform_initialize(
		flagDecoder,
		args,
		impl.hj,
		impl.kR,
		impl.kl,
		function(sendToApp, initialModel) {
			var divertHrefToApp = impl.cg && impl.cg(sendToApp)
			var view = impl.kV;
			var title = _VirtualDom_doc.title;
			var bodyNode = _VirtualDom_doc.body;
			var currNode = _VirtualDom_virtualize(bodyNode);
			return _Browser_makeAnimator(initialModel, function(model)
			{
				_VirtualDom_divertHrefToApp = divertHrefToApp;
				var doc = view(model);
				var nextNode = _VirtualDom_node('body')(_List_Nil)(doc.fl);
				var patches = _VirtualDom_diff(currNode, nextNode);
				bodyNode = _VirtualDom_applyPatches(bodyNode, currNode, patches, sendToApp);
				currNode = nextNode;
				_VirtualDom_divertHrefToApp = 0;
				(title !== doc.eK) && (_VirtualDom_doc.title = title = doc.eK);
			});
		}
	);
});



// ANIMATION


var _Browser_cancelAnimationFrame =
	typeof cancelAnimationFrame !== 'undefined'
		? cancelAnimationFrame
		: function(id) { clearTimeout(id); };

var _Browser_requestAnimationFrame =
	typeof requestAnimationFrame !== 'undefined'
		? requestAnimationFrame
		: function(callback) { return setTimeout(callback, 1000 / 60); };


function _Browser_makeAnimator(model, draw)
{
	draw(model);

	var state = 0;

	function updateIfNeeded()
	{
		state = state === 1
			? 0
			: ( _Browser_requestAnimationFrame(updateIfNeeded), draw(model), 1 );
	}

	return function(nextModel, isSync)
	{
		model = nextModel;

		isSync
			? ( draw(model),
				state === 2 && (state = 1)
				)
			: ( state === 0 && _Browser_requestAnimationFrame(updateIfNeeded),
				state = 2
				);
	};
}



// APPLICATION


function _Browser_application(impl)
{
	var onUrlChange = impl.jA;
	var onUrlRequest = impl.jB;
	var key = function() { key.a(onUrlChange(_Browser_getUrl())); };

	return _Browser_document({
		cg: function(sendToApp)
		{
			key.a = sendToApp;
			_Browser_window.addEventListener('popstate', key);
			_Browser_window.navigator.userAgent.indexOf('Trident') < 0 || _Browser_window.addEventListener('hashchange', key);

			return F2(function(domNode, event)
			{
				if (!event.ctrlKey && !event.metaKey && !event.shiftKey && event.button < 1 && !domNode.target && !domNode.hasAttribute('download'))
				{
					event.preventDefault();
					var href = domNode.href;
					var curr = _Browser_getUrl();
					var next = $elm$url$Url$fromString(href).a;
					sendToApp(onUrlRequest(
						(next
							&& curr.ec === next.ec
							&& curr.$7 === next.$7
							&& curr.d4.a === next.d4.a
						)
							? $elm$browser$Browser$Internal(next)
							: $elm$browser$Browser$External(href)
					));
				}
			});
		},
		hj: function(flags)
		{
			return A3(impl.hj, flags, _Browser_getUrl(), key);
		},
		kV: impl.kV,
		kR: impl.kR,
		kl: impl.kl
	});
}

function _Browser_getUrl()
{
	return $elm$url$Url$fromString(_VirtualDom_doc.location.href).a || _Debug_crash(1);
}

var _Browser_go = F2(function(key, n)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function() {
		n && history.go(n);
		key();
	}));
});

var _Browser_pushUrl = F2(function(key, url)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function() {
		history.pushState({}, '', url);
		key();
	}));
});

var _Browser_replaceUrl = F2(function(key, url)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function() {
		history.replaceState({}, '', url);
		key();
	}));
});



// GLOBAL EVENTS


var _Browser_fakeNode = { addEventListener: function() {}, removeEventListener: function() {} };
var _Browser_doc = typeof document !== 'undefined' ? document : _Browser_fakeNode;
var _Browser_window = typeof window !== 'undefined' ? window : _Browser_fakeNode;

var _Browser_on = F3(function(node, eventName, sendToSelf)
{
	return _Scheduler_spawn(_Scheduler_binding(function(callback)
	{
		function handler(event)	{ _Scheduler_rawSpawn(sendToSelf(event)); }
		node.addEventListener(eventName, handler, _VirtualDom_passiveSupported && { passive: true });
		return function() { node.removeEventListener(eventName, handler); };
	}));
});

var _Browser_decodeEvent = F2(function(decoder, event)
{
	var result = _Json_runHelp(decoder, event);
	return $elm$core$Result$isOk(result) ? $elm$core$Maybe$Just(result.a) : $elm$core$Maybe$Nothing;
});



// PAGE VISIBILITY


function _Browser_visibilityInfo()
{
	return (typeof _VirtualDom_doc.hidden !== 'undefined')
		? { gU: 'hidden', fz: 'visibilitychange' }
		:
	(typeof _VirtualDom_doc.mozHidden !== 'undefined')
		? { gU: 'mozHidden', fz: 'mozvisibilitychange' }
		:
	(typeof _VirtualDom_doc.msHidden !== 'undefined')
		? { gU: 'msHidden', fz: 'msvisibilitychange' }
		:
	(typeof _VirtualDom_doc.webkitHidden !== 'undefined')
		? { gU: 'webkitHidden', fz: 'webkitvisibilitychange' }
		: { gU: 'hidden', fz: 'visibilitychange' };
}



// ANIMATION FRAMES


function _Browser_rAF()
{
	return _Scheduler_binding(function(callback)
	{
		var id = _Browser_requestAnimationFrame(function() {
			callback(_Scheduler_succeed(Date.now()));
		});

		return function() {
			_Browser_cancelAnimationFrame(id);
		};
	});
}


function _Browser_now()
{
	return _Scheduler_binding(function(callback)
	{
		callback(_Scheduler_succeed(Date.now()));
	});
}



// DOM STUFF


function _Browser_withNode(id, doStuff)
{
	return _Scheduler_binding(function(callback)
	{
		_Browser_requestAnimationFrame(function() {
			var node = document.getElementById(id);
			callback(node
				? _Scheduler_succeed(doStuff(node))
				: _Scheduler_fail($elm$browser$Browser$Dom$NotFound(id))
			);
		});
	});
}


function _Browser_withWindow(doStuff)
{
	return _Scheduler_binding(function(callback)
	{
		_Browser_requestAnimationFrame(function() {
			callback(_Scheduler_succeed(doStuff()));
		});
	});
}


// FOCUS and BLUR


var _Browser_call = F2(function(functionName, id)
{
	return _Browser_withNode(id, function(node) {
		node[functionName]();
		return _Utils_Tuple0;
	});
});



// WINDOW VIEWPORT


function _Browser_getViewport()
{
	return {
		eo: _Browser_getScene(),
		eX: {
			e2: _Browser_window.pageXOffset,
			e3: _Browser_window.pageYOffset,
			e1: _Browser_doc.documentElement.clientWidth,
			dm: _Browser_doc.documentElement.clientHeight
		}
	};
}

function _Browser_getScene()
{
	var body = _Browser_doc.body;
	var elem = _Browser_doc.documentElement;
	return {
		e1: Math.max(body.scrollWidth, body.offsetWidth, elem.scrollWidth, elem.offsetWidth, elem.clientWidth),
		dm: Math.max(body.scrollHeight, body.offsetHeight, elem.scrollHeight, elem.offsetHeight, elem.clientHeight)
	};
}

var _Browser_setViewport = F2(function(x, y)
{
	return _Browser_withWindow(function()
	{
		_Browser_window.scroll(x, y);
		return _Utils_Tuple0;
	});
});



// ELEMENT VIEWPORT


function _Browser_getViewportOf(id)
{
	return _Browser_withNode(id, function(node)
	{
		return {
			eo: {
				e1: node.scrollWidth,
				dm: node.scrollHeight
			},
			eX: {
				e2: node.scrollLeft,
				e3: node.scrollTop,
				e1: node.clientWidth,
				dm: node.clientHeight
			}
		};
	});
}


var _Browser_setViewportOf = F3(function(id, x, y)
{
	return _Browser_withNode(id, function(node)
	{
		node.scrollLeft = x;
		node.scrollTop = y;
		return _Utils_Tuple0;
	});
});



// ELEMENT


function _Browser_getElement(id)
{
	return _Browser_withNode(id, function(node)
	{
		var rect = node.getBoundingClientRect();
		var x = _Browser_window.pageXOffset;
		var y = _Browser_window.pageYOffset;
		return {
			eo: _Browser_getScene(),
			eX: {
				e2: x,
				e3: y,
				e1: _Browser_doc.documentElement.clientWidth,
				dm: _Browser_doc.documentElement.clientHeight
			},
			gj: {
				e2: x + rect.left,
				e3: y + rect.top,
				e1: rect.width,
				dm: rect.height
			}
		};
	});
}



// LOAD and RELOAD


function _Browser_reload(skipCache)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function(callback)
	{
		_VirtualDom_doc.location.reload(skipCache);
	}));
}

function _Browser_load(url)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function(callback)
	{
		try
		{
			_Browser_window.location = url;
		}
		catch(err)
		{
			// Only Firefox can throw a NS_ERROR_MALFORMED_URI exception here.
			// Other browsers reload the page, so let's be consistent about that.
			_VirtualDom_doc.location.reload(false);
		}
	}));
}



var _Bitwise_and = F2(function(a, b)
{
	return a & b;
});

var _Bitwise_or = F2(function(a, b)
{
	return a | b;
});

var _Bitwise_xor = F2(function(a, b)
{
	return a ^ b;
});

function _Bitwise_complement(a)
{
	return ~a;
};

var _Bitwise_shiftLeftBy = F2(function(offset, a)
{
	return a << offset;
});

var _Bitwise_shiftRightBy = F2(function(offset, a)
{
	return a >> offset;
});

var _Bitwise_shiftRightZfBy = F2(function(offset, a)
{
	return a >>> offset;
});
var $elm$core$List$cons = _List_cons;
var $elm$core$Elm$JsArray$foldr = _JsArray_foldr;
var $elm$core$Array$foldr = F3(
	function (func, baseCase, _v0) {
		var tree = _v0.c;
		var tail = _v0.d;
		var helper = F2(
			function (node, acc) {
				if (!node.$) {
					var subTree = node.a;
					return A3($elm$core$Elm$JsArray$foldr, helper, acc, subTree);
				} else {
					var values = node.a;
					return A3($elm$core$Elm$JsArray$foldr, func, acc, values);
				}
			});
		return A3(
			$elm$core$Elm$JsArray$foldr,
			helper,
			A3($elm$core$Elm$JsArray$foldr, func, baseCase, tail),
			tree);
	});
var $elm$core$Array$toList = function (array) {
	return A3($elm$core$Array$foldr, $elm$core$List$cons, _List_Nil, array);
};
var $elm$core$Dict$foldr = F3(
	function (func, acc, t) {
		foldr:
		while (true) {
			if (t.$ === -2) {
				return acc;
			} else {
				var key = t.b;
				var value = t.c;
				var left = t.d;
				var right = t.e;
				var $temp$func = func,
					$temp$acc = A3(
					func,
					key,
					value,
					A3($elm$core$Dict$foldr, func, acc, right)),
					$temp$t = left;
				func = $temp$func;
				acc = $temp$acc;
				t = $temp$t;
				continue foldr;
			}
		}
	});
var $elm$core$Dict$toList = function (dict) {
	return A3(
		$elm$core$Dict$foldr,
		F3(
			function (key, value, list) {
				return A2(
					$elm$core$List$cons,
					_Utils_Tuple2(key, value),
					list);
			}),
		_List_Nil,
		dict);
};
var $elm$core$Dict$keys = function (dict) {
	return A3(
		$elm$core$Dict$foldr,
		F3(
			function (key, value, keyList) {
				return A2($elm$core$List$cons, key, keyList);
			}),
		_List_Nil,
		dict);
};
var $elm$core$Set$toList = function (_v0) {
	var dict = _v0;
	return $elm$core$Dict$keys(dict);
};
var $elm$core$Basics$EQ = 1;
var $elm$core$Basics$GT = 2;
var $elm$core$Basics$LT = 0;
var $elm$core$Maybe$Just = function (a) {
	return {$: 0, a: a};
};
var $elm$core$Maybe$Nothing = {$: 1};
var $author$project$ReportApp$Stored = function (a) {
	return {$: 24, a: a};
};
var $elm$core$Result$Err = function (a) {
	return {$: 1, a: a};
};
var $elm$json$Json$Decode$Failure = F2(
	function (a, b) {
		return {$: 3, a: a, b: b};
	});
var $elm$json$Json$Decode$Field = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$json$Json$Decode$Index = F2(
	function (a, b) {
		return {$: 1, a: a, b: b};
	});
var $elm$core$Result$Ok = function (a) {
	return {$: 0, a: a};
};
var $elm$json$Json$Decode$OneOf = function (a) {
	return {$: 2, a: a};
};
var $elm$core$Basics$False = 1;
var $elm$core$Basics$add = _Basics_add;
var $elm$core$String$all = _String_all;
var $elm$core$Basics$and = _Basics_and;
var $elm$core$Basics$append = _Utils_append;
var $elm$json$Json$Encode$encode = _Json_encode;
var $elm$core$String$fromInt = _String_fromNumber;
var $elm$core$String$join = F2(
	function (sep, chunks) {
		return A2(
			_String_join,
			sep,
			_List_toArray(chunks));
	});
var $elm$core$String$split = F2(
	function (sep, string) {
		return _List_fromArray(
			A2(_String_split, sep, string));
	});
var $elm$json$Json$Decode$indent = function (str) {
	return A2(
		$elm$core$String$join,
		'\n    ',
		A2($elm$core$String$split, '\n', str));
};
var $elm$core$List$foldl = F3(
	function (func, acc, list) {
		foldl:
		while (true) {
			if (!list.b) {
				return acc;
			} else {
				var x = list.a;
				var xs = list.b;
				var $temp$func = func,
					$temp$acc = A2(func, x, acc),
					$temp$list = xs;
				func = $temp$func;
				acc = $temp$acc;
				list = $temp$list;
				continue foldl;
			}
		}
	});
var $elm$core$List$length = function (xs) {
	return A3(
		$elm$core$List$foldl,
		F2(
			function (_v0, i) {
				return i + 1;
			}),
		0,
		xs);
};
var $elm$core$List$map2 = _List_map2;
var $elm$core$Basics$le = _Utils_le;
var $elm$core$Basics$sub = _Basics_sub;
var $elm$core$List$rangeHelp = F3(
	function (lo, hi, list) {
		rangeHelp:
		while (true) {
			if (_Utils_cmp(lo, hi) < 1) {
				var $temp$lo = lo,
					$temp$hi = hi - 1,
					$temp$list = A2($elm$core$List$cons, hi, list);
				lo = $temp$lo;
				hi = $temp$hi;
				list = $temp$list;
				continue rangeHelp;
			} else {
				return list;
			}
		}
	});
var $elm$core$List$range = F2(
	function (lo, hi) {
		return A3($elm$core$List$rangeHelp, lo, hi, _List_Nil);
	});
var $elm$core$List$indexedMap = F2(
	function (f, xs) {
		return A3(
			$elm$core$List$map2,
			f,
			A2(
				$elm$core$List$range,
				0,
				$elm$core$List$length(xs) - 1),
			xs);
	});
var $elm$core$Char$toCode = _Char_toCode;
var $elm$core$Char$isLower = function (_char) {
	var code = $elm$core$Char$toCode(_char);
	return (97 <= code) && (code <= 122);
};
var $elm$core$Char$isUpper = function (_char) {
	var code = $elm$core$Char$toCode(_char);
	return (code <= 90) && (65 <= code);
};
var $elm$core$Basics$or = _Basics_or;
var $elm$core$Char$isAlpha = function (_char) {
	return $elm$core$Char$isLower(_char) || $elm$core$Char$isUpper(_char);
};
var $elm$core$Char$isDigit = function (_char) {
	var code = $elm$core$Char$toCode(_char);
	return (code <= 57) && (48 <= code);
};
var $elm$core$Char$isAlphaNum = function (_char) {
	return $elm$core$Char$isLower(_char) || ($elm$core$Char$isUpper(_char) || $elm$core$Char$isDigit(_char));
};
var $elm$core$List$reverse = function (list) {
	return A3($elm$core$List$foldl, $elm$core$List$cons, _List_Nil, list);
};
var $elm$core$String$uncons = _String_uncons;
var $elm$json$Json$Decode$errorOneOf = F2(
	function (i, error) {
		return '\n\n(' + ($elm$core$String$fromInt(i + 1) + (') ' + $elm$json$Json$Decode$indent(
			$elm$json$Json$Decode$errorToString(error))));
	});
var $elm$json$Json$Decode$errorToString = function (error) {
	return A2($elm$json$Json$Decode$errorToStringHelp, error, _List_Nil);
};
var $elm$json$Json$Decode$errorToStringHelp = F2(
	function (error, context) {
		errorToStringHelp:
		while (true) {
			switch (error.$) {
				case 0:
					var f = error.a;
					var err = error.b;
					var isSimple = function () {
						var _v1 = $elm$core$String$uncons(f);
						if (_v1.$ === 1) {
							return false;
						} else {
							var _v2 = _v1.a;
							var _char = _v2.a;
							var rest = _v2.b;
							return $elm$core$Char$isAlpha(_char) && A2($elm$core$String$all, $elm$core$Char$isAlphaNum, rest);
						}
					}();
					var fieldName = isSimple ? ('.' + f) : ('[\'' + (f + '\']'));
					var $temp$error = err,
						$temp$context = A2($elm$core$List$cons, fieldName, context);
					error = $temp$error;
					context = $temp$context;
					continue errorToStringHelp;
				case 1:
					var i = error.a;
					var err = error.b;
					var indexName = '[' + ($elm$core$String$fromInt(i) + ']');
					var $temp$error = err,
						$temp$context = A2($elm$core$List$cons, indexName, context);
					error = $temp$error;
					context = $temp$context;
					continue errorToStringHelp;
				case 2:
					var errors = error.a;
					if (!errors.b) {
						return 'Ran into a Json.Decode.oneOf with no possibilities' + function () {
							if (!context.b) {
								return '!';
							} else {
								return ' at json' + A2(
									$elm$core$String$join,
									'',
									$elm$core$List$reverse(context));
							}
						}();
					} else {
						if (!errors.b.b) {
							var err = errors.a;
							var $temp$error = err,
								$temp$context = context;
							error = $temp$error;
							context = $temp$context;
							continue errorToStringHelp;
						} else {
							var starter = function () {
								if (!context.b) {
									return 'Json.Decode.oneOf';
								} else {
									return 'The Json.Decode.oneOf at json' + A2(
										$elm$core$String$join,
										'',
										$elm$core$List$reverse(context));
								}
							}();
							var introduction = starter + (' failed in the following ' + ($elm$core$String$fromInt(
								$elm$core$List$length(errors)) + ' ways:'));
							return A2(
								$elm$core$String$join,
								'\n\n',
								A2(
									$elm$core$List$cons,
									introduction,
									A2($elm$core$List$indexedMap, $elm$json$Json$Decode$errorOneOf, errors)));
						}
					}
				default:
					var msg = error.a;
					var json = error.b;
					var introduction = function () {
						if (!context.b) {
							return 'Problem with the given value:\n\n';
						} else {
							return 'Problem with the value at json' + (A2(
								$elm$core$String$join,
								'',
								$elm$core$List$reverse(context)) + ':\n\n    ');
						}
					}();
					return introduction + ($elm$json$Json$Decode$indent(
						A2($elm$json$Json$Encode$encode, 4, json)) + ('\n\n' + msg));
			}
		}
	});
var $elm$core$Array$branchFactor = 32;
var $elm$core$Array$Array_elm_builtin = F4(
	function (a, b, c, d) {
		return {$: 0, a: a, b: b, c: c, d: d};
	});
var $elm$core$Elm$JsArray$empty = _JsArray_empty;
var $elm$core$Basics$ceiling = _Basics_ceiling;
var $elm$core$Basics$fdiv = _Basics_fdiv;
var $elm$core$Basics$logBase = F2(
	function (base, number) {
		return _Basics_log(number) / _Basics_log(base);
	});
var $elm$core$Basics$toFloat = _Basics_toFloat;
var $elm$core$Array$shiftStep = $elm$core$Basics$ceiling(
	A2($elm$core$Basics$logBase, 2, $elm$core$Array$branchFactor));
var $elm$core$Array$empty = A4($elm$core$Array$Array_elm_builtin, 0, $elm$core$Array$shiftStep, $elm$core$Elm$JsArray$empty, $elm$core$Elm$JsArray$empty);
var $elm$core$Elm$JsArray$initialize = _JsArray_initialize;
var $elm$core$Array$Leaf = function (a) {
	return {$: 1, a: a};
};
var $elm$core$Basics$apL = F2(
	function (f, x) {
		return f(x);
	});
var $elm$core$Basics$apR = F2(
	function (x, f) {
		return f(x);
	});
var $elm$core$Basics$eq = _Utils_equal;
var $elm$core$Basics$floor = _Basics_floor;
var $elm$core$Elm$JsArray$length = _JsArray_length;
var $elm$core$Basics$gt = _Utils_gt;
var $elm$core$Basics$max = F2(
	function (x, y) {
		return (_Utils_cmp(x, y) > 0) ? x : y;
	});
var $elm$core$Basics$mul = _Basics_mul;
var $elm$core$Array$SubTree = function (a) {
	return {$: 0, a: a};
};
var $elm$core$Elm$JsArray$initializeFromList = _JsArray_initializeFromList;
var $elm$core$Array$compressNodes = F2(
	function (nodes, acc) {
		compressNodes:
		while (true) {
			var _v0 = A2($elm$core$Elm$JsArray$initializeFromList, $elm$core$Array$branchFactor, nodes);
			var node = _v0.a;
			var remainingNodes = _v0.b;
			var newAcc = A2(
				$elm$core$List$cons,
				$elm$core$Array$SubTree(node),
				acc);
			if (!remainingNodes.b) {
				return $elm$core$List$reverse(newAcc);
			} else {
				var $temp$nodes = remainingNodes,
					$temp$acc = newAcc;
				nodes = $temp$nodes;
				acc = $temp$acc;
				continue compressNodes;
			}
		}
	});
var $elm$core$Tuple$first = function (_v0) {
	var x = _v0.a;
	return x;
};
var $elm$core$Array$treeFromBuilder = F2(
	function (nodeList, nodeListSize) {
		treeFromBuilder:
		while (true) {
			var newNodeSize = $elm$core$Basics$ceiling(nodeListSize / $elm$core$Array$branchFactor);
			if (newNodeSize === 1) {
				return A2($elm$core$Elm$JsArray$initializeFromList, $elm$core$Array$branchFactor, nodeList).a;
			} else {
				var $temp$nodeList = A2($elm$core$Array$compressNodes, nodeList, _List_Nil),
					$temp$nodeListSize = newNodeSize;
				nodeList = $temp$nodeList;
				nodeListSize = $temp$nodeListSize;
				continue treeFromBuilder;
			}
		}
	});
var $elm$core$Array$builderToArray = F2(
	function (reverseNodeList, builder) {
		if (!builder.s) {
			return A4(
				$elm$core$Array$Array_elm_builtin,
				$elm$core$Elm$JsArray$length(builder.A),
				$elm$core$Array$shiftStep,
				$elm$core$Elm$JsArray$empty,
				builder.A);
		} else {
			var treeLen = builder.s * $elm$core$Array$branchFactor;
			var depth = $elm$core$Basics$floor(
				A2($elm$core$Basics$logBase, $elm$core$Array$branchFactor, treeLen - 1));
			var correctNodeList = reverseNodeList ? $elm$core$List$reverse(builder.B) : builder.B;
			var tree = A2($elm$core$Array$treeFromBuilder, correctNodeList, builder.s);
			return A4(
				$elm$core$Array$Array_elm_builtin,
				$elm$core$Elm$JsArray$length(builder.A) + treeLen,
				A2($elm$core$Basics$max, 5, depth * $elm$core$Array$shiftStep),
				tree,
				builder.A);
		}
	});
var $elm$core$Basics$idiv = _Basics_idiv;
var $elm$core$Basics$lt = _Utils_lt;
var $elm$core$Array$initializeHelp = F5(
	function (fn, fromIndex, len, nodeList, tail) {
		initializeHelp:
		while (true) {
			if (fromIndex < 0) {
				return A2(
					$elm$core$Array$builderToArray,
					false,
					{B: nodeList, s: (len / $elm$core$Array$branchFactor) | 0, A: tail});
			} else {
				var leaf = $elm$core$Array$Leaf(
					A3($elm$core$Elm$JsArray$initialize, $elm$core$Array$branchFactor, fromIndex, fn));
				var $temp$fn = fn,
					$temp$fromIndex = fromIndex - $elm$core$Array$branchFactor,
					$temp$len = len,
					$temp$nodeList = A2($elm$core$List$cons, leaf, nodeList),
					$temp$tail = tail;
				fn = $temp$fn;
				fromIndex = $temp$fromIndex;
				len = $temp$len;
				nodeList = $temp$nodeList;
				tail = $temp$tail;
				continue initializeHelp;
			}
		}
	});
var $elm$core$Basics$remainderBy = _Basics_remainderBy;
var $elm$core$Array$initialize = F2(
	function (len, fn) {
		if (len <= 0) {
			return $elm$core$Array$empty;
		} else {
			var tailLen = len % $elm$core$Array$branchFactor;
			var tail = A3($elm$core$Elm$JsArray$initialize, tailLen, len - tailLen, fn);
			var initialFromIndex = (len - tailLen) - $elm$core$Array$branchFactor;
			return A5($elm$core$Array$initializeHelp, fn, initialFromIndex, len, _List_Nil, tail);
		}
	});
var $elm$core$Basics$True = 0;
var $elm$core$Result$isOk = function (result) {
	if (!result.$) {
		return true;
	} else {
		return false;
	}
};
var $elm$json$Json$Decode$andThen = _Json_andThen;
var $elm$core$Platform$Sub$batch = _Platform_batch;
var $elm$json$Json$Decode$bool = _Json_decodeBool;
var $elm$json$Json$Decode$map = _Json_map1;
var $elm$json$Json$Decode$map2 = _Json_map2;
var $elm$json$Json$Decode$succeed = _Json_succeed;
var $elm$virtual_dom$VirtualDom$toHandlerInt = function (handler) {
	switch (handler.$) {
		case 0:
			return 0;
		case 1:
			return 1;
		case 2:
			return 2;
		default:
			return 3;
	}
};
var $elm$browser$Browser$External = function (a) {
	return {$: 1, a: a};
};
var $elm$browser$Browser$Internal = function (a) {
	return {$: 0, a: a};
};
var $elm$core$Basics$identity = function (x) {
	return x;
};
var $elm$browser$Browser$Dom$NotFound = $elm$core$Basics$identity;
var $elm$url$Url$Http = 0;
var $elm$url$Url$Https = 1;
var $elm$url$Url$Url = F6(
	function (protocol, host, port_, path, query, fragment) {
		return {df: fragment, $7: host, jI: path, d4: port_, ec: protocol, ed: query};
	});
var $elm$core$String$contains = _String_contains;
var $elm$core$String$length = _String_length;
var $elm$core$String$slice = _String_slice;
var $elm$core$String$dropLeft = F2(
	function (n, string) {
		return (n < 1) ? string : A3(
			$elm$core$String$slice,
			n,
			$elm$core$String$length(string),
			string);
	});
var $elm$core$String$indexes = _String_indexes;
var $elm$core$String$isEmpty = function (string) {
	return string === '';
};
var $elm$core$String$left = F2(
	function (n, string) {
		return (n < 1) ? '' : A3($elm$core$String$slice, 0, n, string);
	});
var $elm$core$String$toInt = _String_toInt;
var $elm$url$Url$chompBeforePath = F5(
	function (protocol, path, params, frag, str) {
		if ($elm$core$String$isEmpty(str) || A2($elm$core$String$contains, '@', str)) {
			return $elm$core$Maybe$Nothing;
		} else {
			var _v0 = A2($elm$core$String$indexes, ':', str);
			if (!_v0.b) {
				return $elm$core$Maybe$Just(
					A6($elm$url$Url$Url, protocol, str, $elm$core$Maybe$Nothing, path, params, frag));
			} else {
				if (!_v0.b.b) {
					var i = _v0.a;
					var _v1 = $elm$core$String$toInt(
						A2($elm$core$String$dropLeft, i + 1, str));
					if (_v1.$ === 1) {
						return $elm$core$Maybe$Nothing;
					} else {
						var port_ = _v1;
						return $elm$core$Maybe$Just(
							A6(
								$elm$url$Url$Url,
								protocol,
								A2($elm$core$String$left, i, str),
								port_,
								path,
								params,
								frag));
					}
				} else {
					return $elm$core$Maybe$Nothing;
				}
			}
		}
	});
var $elm$url$Url$chompBeforeQuery = F4(
	function (protocol, params, frag, str) {
		if ($elm$core$String$isEmpty(str)) {
			return $elm$core$Maybe$Nothing;
		} else {
			var _v0 = A2($elm$core$String$indexes, '/', str);
			if (!_v0.b) {
				return A5($elm$url$Url$chompBeforePath, protocol, '/', params, frag, str);
			} else {
				var i = _v0.a;
				return A5(
					$elm$url$Url$chompBeforePath,
					protocol,
					A2($elm$core$String$dropLeft, i, str),
					params,
					frag,
					A2($elm$core$String$left, i, str));
			}
		}
	});
var $elm$url$Url$chompBeforeFragment = F3(
	function (protocol, frag, str) {
		if ($elm$core$String$isEmpty(str)) {
			return $elm$core$Maybe$Nothing;
		} else {
			var _v0 = A2($elm$core$String$indexes, '?', str);
			if (!_v0.b) {
				return A4($elm$url$Url$chompBeforeQuery, protocol, $elm$core$Maybe$Nothing, frag, str);
			} else {
				var i = _v0.a;
				return A4(
					$elm$url$Url$chompBeforeQuery,
					protocol,
					$elm$core$Maybe$Just(
						A2($elm$core$String$dropLeft, i + 1, str)),
					frag,
					A2($elm$core$String$left, i, str));
			}
		}
	});
var $elm$url$Url$chompAfterProtocol = F2(
	function (protocol, str) {
		if ($elm$core$String$isEmpty(str)) {
			return $elm$core$Maybe$Nothing;
		} else {
			var _v0 = A2($elm$core$String$indexes, '#', str);
			if (!_v0.b) {
				return A3($elm$url$Url$chompBeforeFragment, protocol, $elm$core$Maybe$Nothing, str);
			} else {
				var i = _v0.a;
				return A3(
					$elm$url$Url$chompBeforeFragment,
					protocol,
					$elm$core$Maybe$Just(
						A2($elm$core$String$dropLeft, i + 1, str)),
					A2($elm$core$String$left, i, str));
			}
		}
	});
var $elm$core$String$startsWith = _String_startsWith;
var $elm$url$Url$fromString = function (str) {
	return A2($elm$core$String$startsWith, 'http://', str) ? A2(
		$elm$url$Url$chompAfterProtocol,
		0,
		A2($elm$core$String$dropLeft, 7, str)) : (A2($elm$core$String$startsWith, 'https://', str) ? A2(
		$elm$url$Url$chompAfterProtocol,
		1,
		A2($elm$core$String$dropLeft, 8, str)) : $elm$core$Maybe$Nothing);
};
var $elm$core$Basics$never = function (_v0) {
	never:
	while (true) {
		var nvr = _v0;
		var $temp$_v0 = nvr;
		_v0 = $temp$_v0;
		continue never;
	}
};
var $elm$core$Task$Perform = $elm$core$Basics$identity;
var $elm$core$Task$succeed = _Scheduler_succeed;
var $elm$core$Task$init = $elm$core$Task$succeed(0);
var $elm$core$List$foldrHelper = F4(
	function (fn, acc, ctr, ls) {
		if (!ls.b) {
			return acc;
		} else {
			var a = ls.a;
			var r1 = ls.b;
			if (!r1.b) {
				return A2(fn, a, acc);
			} else {
				var b = r1.a;
				var r2 = r1.b;
				if (!r2.b) {
					return A2(
						fn,
						a,
						A2(fn, b, acc));
				} else {
					var c = r2.a;
					var r3 = r2.b;
					if (!r3.b) {
						return A2(
							fn,
							a,
							A2(
								fn,
								b,
								A2(fn, c, acc)));
					} else {
						var d = r3.a;
						var r4 = r3.b;
						var res = (ctr > 500) ? A3(
							$elm$core$List$foldl,
							fn,
							acc,
							$elm$core$List$reverse(r4)) : A4($elm$core$List$foldrHelper, fn, acc, ctr + 1, r4);
						return A2(
							fn,
							a,
							A2(
								fn,
								b,
								A2(
									fn,
									c,
									A2(fn, d, res))));
					}
				}
			}
		}
	});
var $elm$core$List$foldr = F3(
	function (fn, acc, ls) {
		return A4($elm$core$List$foldrHelper, fn, acc, 0, ls);
	});
var $elm$core$List$map = F2(
	function (f, xs) {
		return A3(
			$elm$core$List$foldr,
			F2(
				function (x, acc) {
					return A2(
						$elm$core$List$cons,
						f(x),
						acc);
				}),
			_List_Nil,
			xs);
	});
var $elm$core$Task$andThen = _Scheduler_andThen;
var $elm$core$Task$map = F2(
	function (func, taskA) {
		return A2(
			$elm$core$Task$andThen,
			function (a) {
				return $elm$core$Task$succeed(
					func(a));
			},
			taskA);
	});
var $elm$core$Task$map2 = F3(
	function (func, taskA, taskB) {
		return A2(
			$elm$core$Task$andThen,
			function (a) {
				return A2(
					$elm$core$Task$andThen,
					function (b) {
						return $elm$core$Task$succeed(
							A2(func, a, b));
					},
					taskB);
			},
			taskA);
	});
var $elm$core$Task$sequence = function (tasks) {
	return A3(
		$elm$core$List$foldr,
		$elm$core$Task$map2($elm$core$List$cons),
		$elm$core$Task$succeed(_List_Nil),
		tasks);
};
var $elm$core$Platform$sendToApp = _Platform_sendToApp;
var $elm$core$Task$spawnCmd = F2(
	function (router, _v0) {
		var task = _v0;
		return _Scheduler_spawn(
			A2(
				$elm$core$Task$andThen,
				$elm$core$Platform$sendToApp(router),
				task));
	});
var $elm$core$Task$onEffects = F3(
	function (router, commands, state) {
		return A2(
			$elm$core$Task$map,
			function (_v0) {
				return 0;
			},
			$elm$core$Task$sequence(
				A2(
					$elm$core$List$map,
					$elm$core$Task$spawnCmd(router),
					commands)));
	});
var $elm$core$Task$onSelfMsg = F3(
	function (_v0, _v1, _v2) {
		return $elm$core$Task$succeed(0);
	});
var $elm$core$Task$cmdMap = F2(
	function (tagger, _v0) {
		var task = _v0;
		return A2($elm$core$Task$map, tagger, task);
	});
_Platform_effectManagers['Task'] = _Platform_createManager($elm$core$Task$init, $elm$core$Task$onEffects, $elm$core$Task$onSelfMsg, $elm$core$Task$cmdMap);
var $elm$core$Task$command = _Platform_leaf('Task');
var $elm$core$Task$perform = F2(
	function (toMessage, task) {
		return $elm$core$Task$command(
			A2($elm$core$Task$map, toMessage, task));
	});
var $elm$browser$Browser$element = _Browser_element;
var $elm$json$Json$Decode$field = _Json_decodeField;
var $author$project$Modern$Activity$Added = 0;
var $author$project$Modern$PullRequests$Latest = 0;
var $author$project$Modern$Activity$Merges = 0;
var $author$project$Modern$Route$Overview = {$: 0};
var $author$project$Modern$PullRequests$Summary = 0;
var $elm$core$Set$Set_elm_builtin = $elm$core$Basics$identity;
var $elm$core$Dict$RBEmpty_elm_builtin = {$: -2};
var $elm$core$Dict$empty = $elm$core$Dict$RBEmpty_elm_builtin;
var $elm$core$Set$empty = $elm$core$Dict$empty;
var $elm$core$Dict$Black = 1;
var $elm$core$Dict$RBNode_elm_builtin = F5(
	function (a, b, c, d, e) {
		return {$: -1, a: a, b: b, c: c, d: d, e: e};
	});
var $elm$core$Dict$Red = 0;
var $elm$core$Dict$balance = F5(
	function (color, key, value, left, right) {
		if ((right.$ === -1) && (!right.a)) {
			var _v1 = right.a;
			var rK = right.b;
			var rV = right.c;
			var rLeft = right.d;
			var rRight = right.e;
			if ((left.$ === -1) && (!left.a)) {
				var _v3 = left.a;
				var lK = left.b;
				var lV = left.c;
				var lLeft = left.d;
				var lRight = left.e;
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					0,
					key,
					value,
					A5($elm$core$Dict$RBNode_elm_builtin, 1, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 1, rK, rV, rLeft, rRight));
			} else {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					color,
					rK,
					rV,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, key, value, left, rLeft),
					rRight);
			}
		} else {
			if ((((left.$ === -1) && (!left.a)) && (left.d.$ === -1)) && (!left.d.a)) {
				var _v5 = left.a;
				var lK = left.b;
				var lV = left.c;
				var _v6 = left.d;
				var _v7 = _v6.a;
				var llK = _v6.b;
				var llV = _v6.c;
				var llLeft = _v6.d;
				var llRight = _v6.e;
				var lRight = left.e;
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					0,
					lK,
					lV,
					A5($elm$core$Dict$RBNode_elm_builtin, 1, llK, llV, llLeft, llRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 1, key, value, lRight, right));
			} else {
				return A5($elm$core$Dict$RBNode_elm_builtin, color, key, value, left, right);
			}
		}
	});
var $elm$core$Basics$compare = _Utils_compare;
var $elm$core$Dict$insertHelp = F3(
	function (key, value, dict) {
		if (dict.$ === -2) {
			return A5($elm$core$Dict$RBNode_elm_builtin, 0, key, value, $elm$core$Dict$RBEmpty_elm_builtin, $elm$core$Dict$RBEmpty_elm_builtin);
		} else {
			var nColor = dict.a;
			var nKey = dict.b;
			var nValue = dict.c;
			var nLeft = dict.d;
			var nRight = dict.e;
			var _v1 = A2($elm$core$Basics$compare, key, nKey);
			switch (_v1) {
				case 0:
					return A5(
						$elm$core$Dict$balance,
						nColor,
						nKey,
						nValue,
						A3($elm$core$Dict$insertHelp, key, value, nLeft),
						nRight);
				case 1:
					return A5($elm$core$Dict$RBNode_elm_builtin, nColor, nKey, value, nLeft, nRight);
				default:
					return A5(
						$elm$core$Dict$balance,
						nColor,
						nKey,
						nValue,
						nLeft,
						A3($elm$core$Dict$insertHelp, key, value, nRight));
			}
		}
	});
var $elm$core$Dict$insert = F3(
	function (key, value, dict) {
		var _v0 = A3($elm$core$Dict$insertHelp, key, value, dict);
		if ((_v0.$ === -1) && (!_v0.a)) {
			var _v1 = _v0.a;
			var k = _v0.b;
			var v = _v0.c;
			var l = _v0.d;
			var r = _v0.e;
			return A5($elm$core$Dict$RBNode_elm_builtin, 1, k, v, l, r);
		} else {
			var x = _v0;
			return x;
		}
	});
var $elm$core$Set$insert = F2(
	function (key, _v0) {
		var dict = _v0;
		return A3($elm$core$Dict$insert, key, 0, dict);
	});
var $elm$core$Set$fromList = function (list) {
	return A3($elm$core$List$foldl, $elm$core$Set$insert, $elm$core$Set$empty, list);
};
var $elm$core$List$head = function (list) {
	if (list.b) {
		var x = list.a;
		var xs = list.b;
		return $elm$core$Maybe$Just(x);
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $elm$core$Maybe$withDefault = F2(
	function (_default, maybe) {
		if (!maybe.$) {
			var value = maybe.a;
			return value;
		} else {
			return _default;
		}
	});
var $author$project$Modern$Stats$allFilters = function (report) {
	return {
		bo: A2(
			$elm$core$Maybe$withDefault,
			'',
			$elm$core$List$head(report.b1)),
		bD: A2(
			$elm$core$Maybe$withDefault,
			'',
			$elm$core$List$head(
				$elm$core$List$reverse(report.b1))),
		eV: $elm$core$Set$fromList(report.eV)
	};
};
var $elm$core$Maybe$andThen = F2(
	function (callback, maybeValue) {
		if (!maybeValue.$) {
			var value = maybeValue.a;
			return callback(value);
		} else {
			return $elm$core$Maybe$Nothing;
		}
	});
var $elm$core$Basics$composeR = F3(
	function (f, g, x) {
		return g(
			f(x));
	});
var $elm$json$Json$Decode$decodeString = _Json_runOnString;
var $author$project$Modern$PageData$PageData = F6(
	function (report, weights, legends, notices, fileEvidence, sourceReview) {
		return {gx: fileEvidence, hs: legends, jz: notices, j$: report, ke: sourceReview, kZ: weights};
	});
var $author$project$Legend$Legends = F6(
	function (delivered, module_, locVelocity, churn, weightedBreakdown, reportAndOpenPrs) {
		return {fE: churn, c8: delivered, hy: locVelocity, iE: module_, j0: reportAndOpenPrs, kX: weightedBreakdown};
	});
var $elm$json$Json$Decode$index = _Json_decodeIndex;
var $elm$core$Tuple$pair = F2(
	function (a, b) {
		return _Utils_Tuple2(a, b);
	});
var $elm$json$Json$Decode$string = _Json_decodeString;
var $author$project$Legend$columnDecoder = A3(
	$elm$json$Json$Decode$map2,
	$elm$core$Tuple$pair,
	A2($elm$json$Json$Decode$index, 0, $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$index, 1, $elm$json$Json$Decode$string));
var $elm$json$Json$Decode$list = _Json_decodeList;
var $elm$json$Json$Decode$map6 = _Json_map6;
var $author$project$Legend$decoder = A7(
	$elm$json$Json$Decode$map6,
	$author$project$Legend$Legends,
	A2(
		$elm$json$Json$Decode$field,
		'delivered',
		$elm$json$Json$Decode$list($author$project$Legend$columnDecoder)),
	A2(
		$elm$json$Json$Decode$field,
		'module',
		$elm$json$Json$Decode$list($author$project$Legend$columnDecoder)),
	A2(
		$elm$json$Json$Decode$field,
		'loc_velocity',
		$elm$json$Json$Decode$list($author$project$Legend$columnDecoder)),
	A2(
		$elm$json$Json$Decode$field,
		'churn',
		$elm$json$Json$Decode$list($author$project$Legend$columnDecoder)),
	A2(
		$elm$json$Json$Decode$field,
		'weighted_breakdown',
		$elm$json$Json$Decode$list($author$project$Legend$columnDecoder)),
	A2(
		$elm$json$Json$Decode$field,
		'report_and_open_prs',
		$elm$json$Json$Decode$list($author$project$Legend$columnDecoder)));
var $elm$core$Dict$fromList = function (assocs) {
	return A3(
		$elm$core$List$foldl,
		F2(
			function (_v0, dict) {
				var key = _v0.a;
				var value = _v0.b;
				return A3($elm$core$Dict$insert, key, value, dict);
			}),
		$elm$core$Dict$empty,
		assocs);
};
var $elm$json$Json$Decode$keyValuePairs = _Json_decodeKeyValuePairs;
var $elm$json$Json$Decode$dict = function (decoder) {
	return A2(
		$elm$json$Json$Decode$map,
		$elm$core$Dict$fromList,
		$elm$json$Json$Decode$keyValuePairs(decoder));
};
var $elm$json$Json$Decode$int = _Json_decodeInt;
var $elm$json$Json$Decode$map3 = _Json_map3;
var $author$project$Modern$FileEvidence$Range = F8(
	function (start, end, bucket, sizeUnits, weight, complexity, points, wholeFileMove) {
		return {fp: bucket, cN: complexity, bl: end, d3: points, ew: sizeUnits, aT: start, e_: weight, k_: wholeFileMove};
	});
var $elm$json$Json$Decode$float = _Json_decodeFloat;
var $elm$json$Json$Decode$map8 = _Json_map8;
var $elm$json$Json$Decode$oneOf = _Json_oneOf;
var $author$project$Modern$FileEvidence$rangeList = $elm$json$Json$Decode$list(
	A9(
		$elm$json$Json$Decode$map8,
		$author$project$Modern$FileEvidence$Range,
		A2($elm$json$Json$Decode$field, 'start', $elm$json$Json$Decode$int),
		A2($elm$json$Json$Decode$field, 'end', $elm$json$Json$Decode$int),
		A2($elm$json$Json$Decode$field, 'bucket', $elm$json$Json$Decode$string),
		A2($elm$json$Json$Decode$field, 'size_units', $elm$json$Json$Decode$float),
		A2($elm$json$Json$Decode$field, 'weight', $elm$json$Json$Decode$float),
		A2($elm$json$Json$Decode$field, 'complexity', $elm$json$Json$Decode$float),
		A2($elm$json$Json$Decode$field, 'points', $elm$json$Json$Decode$float),
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'whole_file_move', $elm$json$Json$Decode$bool),
					$elm$json$Json$Decode$succeed(false)
				]))));
var $author$project$Modern$FileEvidence$decoder = A2(
	$elm$json$Json$Decode$map,
	$elm$core$Dict$fromList,
	$elm$json$Json$Decode$list(
		A4(
			$elm$json$Json$Decode$map3,
			F3(
				function (repo, id, files) {
					return _Utils_Tuple2(
						_Utils_Tuple2(repo, id),
						files);
				}),
			A2($elm$json$Json$Decode$field, 'repo', $elm$json$Json$Decode$string),
			A2($elm$json$Json$Decode$field, 'pr_id', $elm$json$Json$Decode$int),
			A2(
				$elm$json$Json$Decode$field,
				'files',
				$elm$json$Json$Decode$dict($author$project$Modern$FileEvidence$rangeList)))));
var $author$project$Modern$SourceReview$File = F2(
	function (isTest, rows) {
		return {aQ: isTest, cc: rows};
	});
var $author$project$Modern$SourceReview$SourceLine = F5(
	function (kind, old, _new, source, tokens) {
		return {a5: kind, i6: _new, dY: old, ey: source, eO: tokens};
	});
var $elm$json$Json$Decode$map5 = _Json_map5;
var $elm$json$Json$Decode$null = _Json_decodeNull;
var $elm$json$Json$Decode$nullable = function (decoder) {
	return $elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				$elm$json$Json$Decode$null($elm$core$Maybe$Nothing),
				A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, decoder)
			]));
};
var $author$project$Modern$SourceReview$decoder = A2(
	$elm$json$Json$Decode$map,
	$elm$core$Dict$fromList,
	$elm$json$Json$Decode$list(
		A4(
			$elm$json$Json$Decode$map3,
			F3(
				function (repo, id, files) {
					return _Utils_Tuple2(
						_Utils_Tuple2(repo, id),
						files);
				}),
			A2($elm$json$Json$Decode$field, 'repo', $elm$json$Json$Decode$string),
			A2($elm$json$Json$Decode$field, 'pr_id', $elm$json$Json$Decode$int),
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2(
						$elm$json$Json$Decode$field,
						'source',
						$elm$json$Json$Decode$dict(
							A3(
								$elm$json$Json$Decode$map2,
								$author$project$Modern$SourceReview$File,
								A2($elm$json$Json$Decode$field, 'is_test', $elm$json$Json$Decode$bool),
								A2(
									$elm$json$Json$Decode$field,
									'rows',
									$elm$json$Json$Decode$list(
										A6(
											$elm$json$Json$Decode$map5,
											$author$project$Modern$SourceReview$SourceLine,
											A2($elm$json$Json$Decode$field, 'kind', $elm$json$Json$Decode$string),
											A2(
												$elm$json$Json$Decode$field,
												'old',
												$elm$json$Json$Decode$nullable($elm$json$Json$Decode$int)),
											A2(
												$elm$json$Json$Decode$field,
												'new',
												$elm$json$Json$Decode$nullable($elm$json$Json$Decode$int)),
											A2($elm$json$Json$Decode$field, 'text', $elm$json$Json$Decode$string),
											A2($elm$json$Json$Decode$field, 'tokens', $elm$json$Json$Decode$int))))))),
						$elm$json$Json$Decode$succeed($elm$core$Dict$empty)
					])))));
var $author$project$Notices$Notices = F2(
	function (weightedLoc, weightedBreakdownOrientation) {
		return {kY: weightedBreakdownOrientation, e$: weightedLoc};
	});
var $author$project$Notices$decoder = A3(
	$elm$json$Json$Decode$map2,
	$author$project$Notices$Notices,
	A2(
		$elm$json$Json$Decode$field,
		'weighted_loc',
		$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
	A2(
		$elm$json$Json$Decode$field,
		'weighted_breakdown_orientation',
		$elm$json$Json$Decode$list($elm$json$Json$Decode$string)));
var $author$project$Generated$Types$EffortWeights = F7(
	function (buckets, moveDetect, crossPrMove, copyDetect, complexity, content, traceability) {
		return {fx: buckets, cN: complexity, bH: content, cO: copyDetect, cY: crossPrMove, dM: moveDetect, kK: traceability};
	});
var $author$project$Generated$Types$BucketWeights = function (bucketFormatting) {
	return function (bucketLow) {
		return function (bucketMediumLow) {
			return function (bucketMediumHigh) {
				return function (bucketHigh) {
					return function (bucketMove) {
						return function (bucketCopy) {
							return function (bucketNew) {
								return function (thresholdLow) {
									return function (thresholdMediumLow) {
										return function (thresholdMediumHigh) {
											return {cH: bucketCopy, fq: bucketFormatting, fr: bucketHigh, fs: bucketLow, ft: bucketMediumHigh, fu: bucketMediumLow, fv: bucketMove, fw: bucketNew, kt: thresholdLow, eJ: thresholdMediumHigh, ku: thresholdMediumLow};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Generated$Types$bucketWeightsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'threshold_medium_high', $elm$json$Json$Decode$float));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'threshold_medium_low', $elm$json$Json$Decode$float));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'threshold_low', $elm$json$Json$Decode$float));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'bucket_new', $elm$json$Json$Decode$float));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'bucket_copy', $elm$json$Json$Decode$float));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2($elm$json$Json$Decode$field, 'bucket_move', $elm$json$Json$Decode$float));
						},
						A2(
							$elm$json$Json$Decode$andThen,
							function (x) {
								return A2(
									$elm$json$Json$Decode$map,
									x,
									A2($elm$json$Json$Decode$field, 'bucket_high', $elm$json$Json$Decode$float));
							},
							A2(
								$elm$json$Json$Decode$andThen,
								function (x) {
									return A2(
										$elm$json$Json$Decode$map,
										x,
										A2($elm$json$Json$Decode$field, 'bucket_medium_high', $elm$json$Json$Decode$float));
								},
								A2(
									$elm$json$Json$Decode$andThen,
									function (x) {
										return A2(
											$elm$json$Json$Decode$map,
											x,
											A2($elm$json$Json$Decode$field, 'bucket_medium_low', $elm$json$Json$Decode$float));
									},
									A2(
										$elm$json$Json$Decode$andThen,
										function (x) {
											return A2(
												$elm$json$Json$Decode$map,
												x,
												A2($elm$json$Json$Decode$field, 'bucket_low', $elm$json$Json$Decode$float));
										},
										A2(
											$elm$json$Json$Decode$andThen,
											function (x) {
												return A2(
													$elm$json$Json$Decode$map,
													x,
													A2($elm$json$Json$Decode$field, 'bucket_formatting', $elm$json$Json$Decode$float));
											},
											$elm$json$Json$Decode$succeed($author$project$Generated$Types$BucketWeights))))))))))));
var $author$project$Generated$Types$ComplexityWeights = F5(
	function (complexityPlain, complexityBranch, complexityNested, complexityCap, tokensPerUnit) {
		return {fJ: complexityBranch, fK: complexityCap, fL: complexityNested, fM: complexityPlain, kF: tokensPerUnit};
	});
var $author$project$Generated$Types$complexityWeightsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'tokens_per_unit', $elm$json$Json$Decode$float));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'complexity_cap', $elm$json$Json$Decode$float));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'complexity_nested', $elm$json$Json$Decode$float));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'complexity_branch', $elm$json$Json$Decode$float));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'complexity_plain', $elm$json$Json$Decode$float));
					},
					$elm$json$Json$Decode$succeed($author$project$Generated$Types$ComplexityWeights))))));
var $author$project$Generated$Types$ContentFactors = F6(
	function (factorProduction, factorTest, factorComment, factorDoc, factorBlank, removedContentWeight) {
		return {gq: factorBlank, gr: factorComment, gs: factorDoc, gt: factorProduction, gu: factorTest, jY: removedContentWeight};
	});
var $author$project$Generated$Types$contentFactorsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'removed_content_weight', $elm$json$Json$Decode$float));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'factor_blank', $elm$json$Json$Decode$float));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'factor_doc', $elm$json$Json$Decode$float));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'factor_comment', $elm$json$Json$Decode$float));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'factor_test', $elm$json$Json$Decode$float));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2($elm$json$Json$Decode$field, 'factor_production', $elm$json$Json$Decode$float));
						},
						$elm$json$Json$Decode$succeed($author$project$Generated$Types$ContentFactors)))))));
var $author$project$Generated$Types$CopyDetectParams = F7(
	function (copyDetectShingleSize, copyDetectMinhashCount, copyDetectLshBands, copyDetectLshRows, copyDetectMinTokens, copyDetectMatchThreshold, copyDetectMaxTreeFiles) {
		return {cP: copyDetectLshBands, cQ: copyDetectLshRows, cR: copyDetectMatchThreshold, cS: copyDetectMaxTreeFiles, cT: copyDetectMinTokens, cU: copyDetectMinhashCount, cV: copyDetectShingleSize};
	});
var $author$project$Generated$Types$copyDetectParamsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'copy_detect_max_tree_files', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'copy_detect_match_threshold', $elm$json$Json$Decode$float));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'copy_detect_min_tokens', $elm$json$Json$Decode$int));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'copy_detect_lsh_rows', $elm$json$Json$Decode$int));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'copy_detect_lsh_bands', $elm$json$Json$Decode$int));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2($elm$json$Json$Decode$field, 'copy_detect_minhash_count', $elm$json$Json$Decode$int));
						},
						A2(
							$elm$json$Json$Decode$andThen,
							function (x) {
								return A2(
									$elm$json$Json$Decode$map,
									x,
									A2($elm$json$Json$Decode$field, 'copy_detect_shingle_size', $elm$json$Json$Decode$int));
							},
							$elm$json$Json$Decode$succeed($author$project$Generated$Types$CopyDetectParams))))))));
var $author$project$Generated$Types$CrossPrMoveDetectParams = F5(
	function (crossPrMoveMatchThreshold, crossPrMoveMinTokens, crossPrMoveMinDistinctTokens, crossPrMoveCandidateBudget, crossPrMoveMaxDays) {
		return {cZ: crossPrMoveCandidateBudget, c_: crossPrMoveMatchThreshold, c$: crossPrMoveMaxDays, c0: crossPrMoveMinDistinctTokens, c1: crossPrMoveMinTokens};
	});
var $author$project$Generated$Types$crossPrMoveDetectParamsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'cross_pr_move_max_days', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'cross_pr_move_candidate_budget', $elm$json$Json$Decode$int));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'cross_pr_move_min_distinct_tokens', $elm$json$Json$Decode$int));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'cross_pr_move_min_tokens', $elm$json$Json$Decode$int));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'cross_pr_move_match_threshold', $elm$json$Json$Decode$float));
					},
					$elm$json$Json$Decode$succeed($author$project$Generated$Types$CrossPrMoveDetectParams))))));
var $author$project$Generated$Types$MoveDetectParams = F4(
	function (moveMatchThreshold, moveMinTokens, moveMinDistinctTokens, moveCandidateBudget) {
		return {dL: moveCandidateBudget, dN: moveMatchThreshold, dO: moveMinDistinctTokens, dP: moveMinTokens};
	});
var $author$project$Generated$Types$moveDetectParamsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'move_candidate_budget', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'move_min_distinct_tokens', $elm$json$Json$Decode$int));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'move_min_tokens', $elm$json$Json$Decode$int));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'move_match_threshold', $elm$json$Json$Decode$float));
				},
				$elm$json$Json$Decode$succeed($author$project$Generated$Types$MoveDetectParams)))));
var $author$project$Generated$Types$TraceabilityConfig = F2(
	function (traceabilityWeight, traceabilityTagPatterns) {
		return {eR: traceabilityTagPatterns, kO: traceabilityWeight};
	});
var $author$project$Generated$Types$traceabilityConfigDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2(
				$elm$json$Json$Decode$field,
				'traceability_tag_patterns',
				$elm$json$Json$Decode$list($elm$json$Json$Decode$string)));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'traceability_weight', $elm$json$Json$Decode$float));
		},
		$elm$json$Json$Decode$succeed($author$project$Generated$Types$TraceabilityConfig)));
var $author$project$Generated$Types$effortWeightsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'traceability', $author$project$Generated$Types$traceabilityConfigDecoder));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'content', $author$project$Generated$Types$contentFactorsDecoder));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'complexity', $author$project$Generated$Types$complexityWeightsDecoder));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'copy_detect', $author$project$Generated$Types$copyDetectParamsDecoder));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'cross_pr_move', $author$project$Generated$Types$crossPrMoveDetectParamsDecoder));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2($elm$json$Json$Decode$field, 'move_detect', $author$project$Generated$Types$moveDetectParamsDecoder));
						},
						A2(
							$elm$json$Json$Decode$andThen,
							function (x) {
								return A2(
									$elm$json$Json$Decode$map,
									x,
									A2($elm$json$Json$Decode$field, 'buckets', $author$project$Generated$Types$bucketWeightsDecoder));
							},
							$elm$json$Json$Decode$succeed($author$project$Generated$Types$EffortWeights))))))));
var $author$project$Modern$PageData$emptyLegends = {fE: _List_Nil, c8: _List_Nil, hy: _List_Nil, iE: _List_Nil, j0: _List_Nil, kX: _List_Nil};
var $author$project$Modern$PageData$emptyNotices = {kY: _List_Nil, e$: _List_Nil};
var $author$project$Modern$Data$churnOf = function (row) {
	var _v0 = _Utils_Tuple2(row.dr.j6, row.gw);
	if ((_v0.a === 13) && (!_v0.b.$)) {
		var _v1 = _v0.a;
		var f = _v0.b.a;
		return $elm$core$Maybe$Just(
			{
				cx: row.f8.kI.cx,
				fF: A2(
					$elm$core$Maybe$andThen,
					function ($) {
						return $.fF;
					},
					row.fE),
				jI: f.jI,
				d5: row.dr.d5,
				d6: row.dr.d6,
				jO: A2(
					$elm$core$Maybe$andThen,
					function ($) {
						return $.jO;
					},
					row.fE),
				ee: row.f8.kI.ee,
				eg: row.dr.eg,
				kT: row.dr.kT
			});
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $author$project$Generated$Types$OpenPr = 6;
var $author$project$Generated$Types$Pr = 0;
var $author$project$Modern$Data$fileOf = F2(
	function (row, f) {
		return {
			cx: row.f8.kI.cx,
			jI: f.jI,
			d3: A2(
				$elm$core$Maybe$andThen,
				function ($) {
					return $.jK;
				},
				row.e$),
			ee: row.f8.kI.ee,
			eA: f.eA
		};
	});
var $elm$core$List$maybeCons = F3(
	function (f, mx, xs) {
		var _v0 = f(mx);
		if (!_v0.$) {
			var x = _v0.a;
			return A2($elm$core$List$cons, x, xs);
		} else {
			return xs;
		}
	});
var $elm$core$List$filterMap = F2(
	function (f, xs) {
		return A3(
			$elm$core$List$foldr,
			$elm$core$List$maybeCons(f),
			_List_Nil,
			xs);
	});
var $elm$core$Dict$get = F2(
	function (targetKey, dict) {
		get:
		while (true) {
			if (dict.$ === -2) {
				return $elm$core$Maybe$Nothing;
			} else {
				var key = dict.b;
				var value = dict.c;
				var left = dict.d;
				var right = dict.e;
				var _v1 = A2($elm$core$Basics$compare, targetKey, key);
				switch (_v1) {
					case 0:
						var $temp$targetKey = targetKey,
							$temp$dict = left;
						targetKey = $temp$targetKey;
						dict = $temp$dict;
						continue get;
					case 1:
						return $elm$core$Maybe$Just(value);
					default:
						var $temp$targetKey = targetKey,
							$temp$dict = right;
						targetKey = $temp$targetKey;
						dict = $temp$dict;
						continue get;
				}
			}
		}
	});
var $elm$core$Maybe$map = F2(
	function (f, maybe) {
		if (!maybe.$) {
			var value = maybe.a;
			return $elm$core$Maybe$Just(
				f(value));
		} else {
			return $elm$core$Maybe$Nothing;
		}
	});
var $author$project$Modern$Data$Closed = 1;
var $author$project$Modern$Data$Merged = 0;
var $author$project$Modern$Data$Open = 2;
var $author$project$Modern$Data$lineMixOf = F2(
	function (stats, b) {
		return {
			cE: A2(
				$elm$core$Maybe$map,
				function (s) {
					return _Utils_Tuple2(s.fj, s.fk);
				},
				stats),
			cM: A2(
				$elm$core$Maybe$map,
				function (s) {
					return _Utils_Tuple2(s.fG, s.fI);
				},
				stats),
			dI: b.iD.cx,
			dJ: b.iD.ee,
			dR: b.i6.cx,
			jR: b.jQ.cx,
			eb: b.jQ.ee,
			ey: A2(
				$elm$core$Maybe$map,
				function (s) {
					return _Utils_Tuple2(s.kc, s.kd);
				},
				stats),
			kq: b.kp.cx,
			eH: b.kp.ee
		};
	});
var $author$project$Modern$Data$prOf = function (row) {
	var ident = row.dr;
	return A2(
		$elm$core$Maybe$map,
		function (id) {
			var state = (ident.j6 === 6) ? 2 : (_Utils_eq(
				ident.d6,
				$elm$core$Maybe$Just('closed')) ? 1 : 0);
			return {
				cx: row.f8.kI.cx,
				cy: $elm$core$Maybe$Nothing,
				a0: (state === 2) ? $elm$core$Maybe$Nothing : ident.iy,
				f9: A2($elm$core$Maybe$withDefault, '', ident.cX),
				aB: _List_Nil,
				bP: id,
				dA: A2(
					$elm$core$Maybe$map,
					$author$project$Modern$Data$lineMixOf(row.f8.hv),
					row.f8.cG),
				ee: row.f8.kI.ee,
				eg: ident.eg,
				kh: state,
				eK: A2($elm$core$Maybe$withDefault, '(untitled)', ident.eK),
				cs: (state === 2) ? ident.iy : $elm$core$Maybe$Nothing,
				eU: ident.d7,
				kT: ident.kT,
				cu: row.e$
			};
		},
		ident.d5);
};
var $elm$core$Dict$getMin = function (dict) {
	getMin:
	while (true) {
		if ((dict.$ === -1) && (dict.d.$ === -1)) {
			var left = dict.d;
			var $temp$dict = left;
			dict = $temp$dict;
			continue getMin;
		} else {
			return dict;
		}
	}
};
var $elm$core$Dict$moveRedLeft = function (dict) {
	if (((dict.$ === -1) && (dict.d.$ === -1)) && (dict.e.$ === -1)) {
		if ((dict.e.d.$ === -1) && (!dict.e.d.a)) {
			var clr = dict.a;
			var k = dict.b;
			var v = dict.c;
			var _v1 = dict.d;
			var lClr = _v1.a;
			var lK = _v1.b;
			var lV = _v1.c;
			var lLeft = _v1.d;
			var lRight = _v1.e;
			var _v2 = dict.e;
			var rClr = _v2.a;
			var rK = _v2.b;
			var rV = _v2.c;
			var rLeft = _v2.d;
			var _v3 = rLeft.a;
			var rlK = rLeft.b;
			var rlV = rLeft.c;
			var rlL = rLeft.d;
			var rlR = rLeft.e;
			var rRight = _v2.e;
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				0,
				rlK,
				rlV,
				A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					rlL),
				A5($elm$core$Dict$RBNode_elm_builtin, 1, rK, rV, rlR, rRight));
		} else {
			var clr = dict.a;
			var k = dict.b;
			var v = dict.c;
			var _v4 = dict.d;
			var lClr = _v4.a;
			var lK = _v4.b;
			var lV = _v4.c;
			var lLeft = _v4.d;
			var lRight = _v4.e;
			var _v5 = dict.e;
			var rClr = _v5.a;
			var rK = _v5.b;
			var rV = _v5.c;
			var rLeft = _v5.d;
			var rRight = _v5.e;
			if (clr === 1) {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight));
			} else {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight));
			}
		}
	} else {
		return dict;
	}
};
var $elm$core$Dict$moveRedRight = function (dict) {
	if (((dict.$ === -1) && (dict.d.$ === -1)) && (dict.e.$ === -1)) {
		if ((dict.d.d.$ === -1) && (!dict.d.d.a)) {
			var clr = dict.a;
			var k = dict.b;
			var v = dict.c;
			var _v1 = dict.d;
			var lClr = _v1.a;
			var lK = _v1.b;
			var lV = _v1.c;
			var _v2 = _v1.d;
			var _v3 = _v2.a;
			var llK = _v2.b;
			var llV = _v2.c;
			var llLeft = _v2.d;
			var llRight = _v2.e;
			var lRight = _v1.e;
			var _v4 = dict.e;
			var rClr = _v4.a;
			var rK = _v4.b;
			var rV = _v4.c;
			var rLeft = _v4.d;
			var rRight = _v4.e;
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				0,
				lK,
				lV,
				A5($elm$core$Dict$RBNode_elm_builtin, 1, llK, llV, llLeft, llRight),
				A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					lRight,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight)));
		} else {
			var clr = dict.a;
			var k = dict.b;
			var v = dict.c;
			var _v5 = dict.d;
			var lClr = _v5.a;
			var lK = _v5.b;
			var lV = _v5.c;
			var lLeft = _v5.d;
			var lRight = _v5.e;
			var _v6 = dict.e;
			var rClr = _v6.a;
			var rK = _v6.b;
			var rV = _v6.c;
			var rLeft = _v6.d;
			var rRight = _v6.e;
			if (clr === 1) {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight));
			} else {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight));
			}
		}
	} else {
		return dict;
	}
};
var $elm$core$Dict$removeHelpPrepEQGT = F7(
	function (targetKey, dict, color, key, value, left, right) {
		if ((left.$ === -1) && (!left.a)) {
			var _v1 = left.a;
			var lK = left.b;
			var lV = left.c;
			var lLeft = left.d;
			var lRight = left.e;
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				color,
				lK,
				lV,
				lLeft,
				A5($elm$core$Dict$RBNode_elm_builtin, 0, key, value, lRight, right));
		} else {
			_v2$2:
			while (true) {
				if ((right.$ === -1) && (right.a === 1)) {
					if (right.d.$ === -1) {
						if (right.d.a === 1) {
							var _v3 = right.a;
							var _v4 = right.d;
							var _v5 = _v4.a;
							return $elm$core$Dict$moveRedRight(dict);
						} else {
							break _v2$2;
						}
					} else {
						var _v6 = right.a;
						var _v7 = right.d;
						return $elm$core$Dict$moveRedRight(dict);
					}
				} else {
					break _v2$2;
				}
			}
			return dict;
		}
	});
var $elm$core$Dict$removeMin = function (dict) {
	if ((dict.$ === -1) && (dict.d.$ === -1)) {
		var color = dict.a;
		var key = dict.b;
		var value = dict.c;
		var left = dict.d;
		var lColor = left.a;
		var lLeft = left.d;
		var right = dict.e;
		if (lColor === 1) {
			if ((lLeft.$ === -1) && (!lLeft.a)) {
				var _v3 = lLeft.a;
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					color,
					key,
					value,
					$elm$core$Dict$removeMin(left),
					right);
			} else {
				var _v4 = $elm$core$Dict$moveRedLeft(dict);
				if (_v4.$ === -1) {
					var nColor = _v4.a;
					var nKey = _v4.b;
					var nValue = _v4.c;
					var nLeft = _v4.d;
					var nRight = _v4.e;
					return A5(
						$elm$core$Dict$balance,
						nColor,
						nKey,
						nValue,
						$elm$core$Dict$removeMin(nLeft),
						nRight);
				} else {
					return $elm$core$Dict$RBEmpty_elm_builtin;
				}
			}
		} else {
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				color,
				key,
				value,
				$elm$core$Dict$removeMin(left),
				right);
		}
	} else {
		return $elm$core$Dict$RBEmpty_elm_builtin;
	}
};
var $elm$core$Dict$removeHelp = F2(
	function (targetKey, dict) {
		if (dict.$ === -2) {
			return $elm$core$Dict$RBEmpty_elm_builtin;
		} else {
			var color = dict.a;
			var key = dict.b;
			var value = dict.c;
			var left = dict.d;
			var right = dict.e;
			if (_Utils_cmp(targetKey, key) < 0) {
				if ((left.$ === -1) && (left.a === 1)) {
					var _v4 = left.a;
					var lLeft = left.d;
					if ((lLeft.$ === -1) && (!lLeft.a)) {
						var _v6 = lLeft.a;
						return A5(
							$elm$core$Dict$RBNode_elm_builtin,
							color,
							key,
							value,
							A2($elm$core$Dict$removeHelp, targetKey, left),
							right);
					} else {
						var _v7 = $elm$core$Dict$moveRedLeft(dict);
						if (_v7.$ === -1) {
							var nColor = _v7.a;
							var nKey = _v7.b;
							var nValue = _v7.c;
							var nLeft = _v7.d;
							var nRight = _v7.e;
							return A5(
								$elm$core$Dict$balance,
								nColor,
								nKey,
								nValue,
								A2($elm$core$Dict$removeHelp, targetKey, nLeft),
								nRight);
						} else {
							return $elm$core$Dict$RBEmpty_elm_builtin;
						}
					}
				} else {
					return A5(
						$elm$core$Dict$RBNode_elm_builtin,
						color,
						key,
						value,
						A2($elm$core$Dict$removeHelp, targetKey, left),
						right);
				}
			} else {
				return A2(
					$elm$core$Dict$removeHelpEQGT,
					targetKey,
					A7($elm$core$Dict$removeHelpPrepEQGT, targetKey, dict, color, key, value, left, right));
			}
		}
	});
var $elm$core$Dict$removeHelpEQGT = F2(
	function (targetKey, dict) {
		if (dict.$ === -1) {
			var color = dict.a;
			var key = dict.b;
			var value = dict.c;
			var left = dict.d;
			var right = dict.e;
			if (_Utils_eq(targetKey, key)) {
				var _v1 = $elm$core$Dict$getMin(right);
				if (_v1.$ === -1) {
					var minKey = _v1.b;
					var minValue = _v1.c;
					return A5(
						$elm$core$Dict$balance,
						color,
						minKey,
						minValue,
						left,
						$elm$core$Dict$removeMin(right));
				} else {
					return $elm$core$Dict$RBEmpty_elm_builtin;
				}
			} else {
				return A5(
					$elm$core$Dict$balance,
					color,
					key,
					value,
					left,
					A2($elm$core$Dict$removeHelp, targetKey, right));
			}
		} else {
			return $elm$core$Dict$RBEmpty_elm_builtin;
		}
	});
var $elm$core$Dict$remove = F2(
	function (key, dict) {
		var _v0 = A2($elm$core$Dict$removeHelp, key, dict);
		if ((_v0.$ === -1) && (!_v0.a)) {
			var _v1 = _v0.a;
			var k = _v0.b;
			var v = _v0.c;
			var l = _v0.d;
			var r = _v0.e;
			return A5($elm$core$Dict$RBNode_elm_builtin, 1, k, v, l, r);
		} else {
			var x = _v0;
			return x;
		}
	});
var $elm$core$Dict$update = F3(
	function (targetKey, alter, dictionary) {
		var _v0 = alter(
			A2($elm$core$Dict$get, targetKey, dictionary));
		if (!_v0.$) {
			var value = _v0.a;
			return A3($elm$core$Dict$insert, targetKey, value, dictionary);
		} else {
			return A2($elm$core$Dict$remove, targetKey, dictionary);
		}
	});
var $author$project$Modern$Data$collectPrs = function (rows) {
	var filesByPr = A3(
		$elm$core$List$foldr,
		F2(
			function (row, acc) {
				var _v0 = _Utils_Tuple3(row.dr.j6, row.dr.d5, row.gw);
				_v0$2:
				while (true) {
					if ((!_v0.b.$) && (!_v0.c.$)) {
						switch (_v0.a) {
							case 1:
								var _v1 = _v0.a;
								var id = _v0.b.a;
								var f = _v0.c.a;
								return A3(
									$elm$core$Dict$update,
									_Utils_Tuple2(row.dr.eg, id),
									function (fs) {
										return $elm$core$Maybe$Just(
											A2(
												$elm$core$List$cons,
												A2($author$project$Modern$Data$fileOf, row, f),
												A2($elm$core$Maybe$withDefault, _List_Nil, fs)));
									},
									acc);
							case 7:
								var _v2 = _v0.a;
								var id = _v0.b.a;
								var f = _v0.c.a;
								return A3(
									$elm$core$Dict$update,
									_Utils_Tuple2(row.dr.eg, id),
									function (fs) {
										return $elm$core$Maybe$Just(
											A2(
												$elm$core$List$cons,
												A2($author$project$Modern$Data$fileOf, row, f),
												A2($elm$core$Maybe$withDefault, _List_Nil, fs)));
									},
									acc);
							default:
								break _v0$2;
						}
					} else {
						break _v0$2;
					}
				}
				return acc;
			}),
		$elm$core$Dict$empty,
		rows);
	return A2(
		$elm$core$List$filterMap,
		function (row) {
			return ((!row.dr.j6) || (row.dr.j6 === 6)) ? A2(
				$elm$core$Maybe$map,
				function (pr) {
					return _Utils_update(
						pr,
						{
							aB: A2(
								$elm$core$Maybe$withDefault,
								_List_Nil,
								A2(
									$elm$core$Dict$get,
									_Utils_Tuple2(pr.eg, pr.bP),
									filesByPr))
						});
				},
				$author$project$Modern$Data$prOf(row)) : $elm$core$Maybe$Nothing;
		},
		rows);
};
var $elm$core$List$append = F2(
	function (xs, ys) {
		if (!ys.b) {
			return xs;
		} else {
			return A3($elm$core$List$foldr, $elm$core$List$cons, ys, xs);
		}
	});
var $elm$core$List$concat = function (lists) {
	return A3($elm$core$List$foldr, $elm$core$List$append, _List_Nil, lists);
};
var $elm$core$List$concatMap = F2(
	function (f, list) {
		return $elm$core$List$concat(
			A2($elm$core$List$map, f, list));
	});
var $elm$core$List$maximum = function (list) {
	if (list.b) {
		var x = list.a;
		var xs = list.b;
		return $elm$core$Maybe$Just(
			A3($elm$core$List$foldl, $elm$core$Basics$max, x, xs));
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $author$project$Generated$Types$Module = 5;
var $author$project$Modern$Data$sideOf = function (t) {
	return {cx: t.dA.cx, aB: t.dd, i4: t.dA.i4, bx: t.bx, ee: t.dA.ee};
};
var $author$project$Modern$Data$moduleOf = function (row) {
	return (row.dr.j6 === 5) ? A2(
		$elm$core$Maybe$map,
		function (m) {
			return {
				cJ: $author$project$Modern$Data$sideOf(m.cJ),
				c8: $author$project$Modern$Data$sideOf(m.c8),
				aB: m.dd,
				i2: m.dK,
				jr: m.jr,
				bx: m.bx
			};
		},
		row.dK) : $elm$core$Maybe$Nothing;
};
var $author$project$Modern$Data$month = function (iso) {
	return A2($elm$core$String$left, 7, iso);
};
var $elm$core$Basics$composeL = F3(
	function (g, f, x) {
		return g(
			f(x));
	});
var $elm$core$List$filter = F2(
	function (isGood, list) {
		return A3(
			$elm$core$List$foldr,
			F2(
				function (x, xs) {
					return isGood(x) ? A2($elm$core$List$cons, x, xs) : xs;
				}),
			_List_Nil,
			list);
	});
var $elm$core$Basics$not = _Basics_not;
var $author$project$Modern$Data$unique = function (xs) {
	return $elm$core$Set$toList(
		$elm$core$Set$fromList(
			A2(
				$elm$core$List$filter,
				A2($elm$core$Basics$composeL, $elm$core$Basics$not, $elm$core$String$isEmpty),
				xs)));
};
var $author$project$Modern$Data$fromRows = function (rows) {
	var prs = $author$project$Modern$Data$collectPrs(rows);
	var stamps = A2(
		$elm$core$List$concatMap,
		function (p) {
			return A2(
				$elm$core$List$cons,
				p.f9,
				A2(
					$elm$core$List$filterMap,
					$elm$core$Basics$identity,
					_List_fromArray(
						[p.a0, p.cs])));
		},
		prs);
	return {
		fe: $elm$core$List$maximum(stamps),
		fE: A2($elm$core$List$filterMap, $author$project$Modern$Data$churnOf, rows),
		b$: A2($elm$core$List$filterMap, $author$project$Modern$Data$moduleOf, rows),
		b1: $author$project$Modern$Data$unique(
			A2(
				$elm$core$List$concatMap,
				function (p) {
					return A2(
						$elm$core$List$cons,
						$author$project$Modern$Data$month(p.f9),
						A2(
							$elm$core$List$filterMap,
							$elm$core$Maybe$map($author$project$Modern$Data$month),
							_List_fromArray(
								[p.a0])));
				},
				prs)),
		bx: prs,
		eh: $author$project$Modern$Data$unique(
			A2(
				$elm$core$List$map,
				function ($) {
					return $.eg;
				},
				prs)),
		eV: $author$project$Modern$Data$unique(
			A2(
				$elm$core$List$map,
				function ($) {
					return $.kT;
				},
				prs))
	};
};
var $author$project$Modern$PageData$optionalField = F3(
	function (name, inner, fallback) {
		return $elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, name, inner),
					$elm$json$Json$Decode$succeed(fallback)
				]));
	});
var $author$project$Generated$Types$Row = F9(
	function (identity, counts, summary, file, moduleInfo, monthlyTrend, locVelocity, churn, weightedLoc) {
		return {fE: churn, f8: counts, gw: file, dr: identity, hy: locVelocity, dK: moduleInfo, iG: monthlyTrend, km: summary, e$: weightedLoc};
	});
var $author$project$Generated$Types$ChurnInfo = F2(
	function (prePrLines, churnPct) {
		return {fF: churnPct, jO: prePrLines};
	});
var $author$project$Generated$Types$churnInfoDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2(
				$elm$json$Json$Decode$field,
				'churn_pct',
				$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2(
					$elm$json$Json$Decode$field,
					'pre_pr_lines',
					$elm$json$Json$Decode$nullable($elm$json$Json$Decode$int)));
		},
		$elm$json$Json$Decode$succeed($author$project$Generated$Types$ChurnInfo)));
var $author$project$Generated$Types$FileInfo = F2(
	function (path, status) {
		return {jI: path, eA: status};
	});
var $author$project$Generated$Types$fileInfoDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'status', $elm$json$Json$Decode$string));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'path', $elm$json$Json$Decode$string));
		},
		$elm$json$Json$Decode$succeed($author$project$Generated$Types$FileInfo)));
var $author$project$Generated$Types$LocVelocityInfo = F5(
	function (bucket, linesAdded, linesRemoved, prsOpened, prsMerged) {
		return {fp: bucket, dB: linesAdded, dC: linesRemoved, jT: prsMerged, jU: prsOpened};
	});
var $author$project$Generated$Types$locVelocityInfoDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'prs_merged', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'prs_opened', $elm$json$Json$Decode$int));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'lines_removed', $elm$json$Json$Decode$int));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'lines_added', $elm$json$Json$Decode$int));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'bucket', $elm$json$Json$Decode$string));
					},
					$elm$json$Json$Decode$succeed($author$project$Generated$Types$LocVelocityInfo))))));
var $author$project$Generated$Types$ModuleInfo = F6(
	function (moduleInfo, prs, fileCount, delivered, closed, noActivity) {
		return {cJ: closed, c8: delivered, dd: fileCount, dK: moduleInfo, jr: noActivity, bx: prs};
	});
var $author$project$Generated$Types$ModuleEffortTotals = F3(
	function (prs, fileCount, lines) {
		return {dd: fileCount, dA: lines, bx: prs};
	});
var $author$project$Generated$Types$LineTotal = F4(
	function (added, removed, net, totalChange) {
		return {cx: added, i4: net, ee: removed, kJ: totalChange};
	});
var $author$project$Generated$Types$lineTotalDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'total_change', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'net', $elm$json$Json$Decode$int));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'removed', $elm$json$Json$Decode$int));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'added', $elm$json$Json$Decode$int));
				},
				$elm$json$Json$Decode$succeed($author$project$Generated$Types$LineTotal)))));
var $author$project$Generated$Types$moduleEffortTotalsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'lines', $author$project$Generated$Types$lineTotalDecoder));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'file_count', $elm$json$Json$Decode$int));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'prs', $elm$json$Json$Decode$int));
			},
			$elm$json$Json$Decode$succeed($author$project$Generated$Types$ModuleEffortTotals))));
var $author$project$Generated$Types$moduleInfoDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'no_activity', $elm$json$Json$Decode$bool));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'closed', $author$project$Generated$Types$moduleEffortTotalsDecoder));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'delivered', $author$project$Generated$Types$moduleEffortTotalsDecoder));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'file_count', $elm$json$Json$Decode$int));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'prs', $elm$json$Json$Decode$int));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2($elm$json$Json$Decode$field, 'module', $elm$json$Json$Decode$string));
						},
						$elm$json$Json$Decode$succeed($author$project$Generated$Types$ModuleInfo)))))));
var $author$project$Generated$Types$MonthlyTrendInfo = F3(
	function (month, openedPrs, mergedPrs) {
		return {iz: mergedPrs, iF: month, jD: openedPrs};
	});
var $author$project$Generated$Types$monthlyTrendInfoDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'merged_prs', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'opened_prs', $elm$json$Json$Decode$int));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'month', $elm$json$Json$Decode$string));
			},
			$elm$json$Json$Decode$succeed($author$project$Generated$Types$MonthlyTrendInfo))));
var $author$project$Generated$Types$PrIdentity = function (rowType) {
	return function (user) {
		return function (repo) {
			return function (prId) {
				return function (title) {
					return function (createdOn) {
						return function (mergedOn) {
							return function (prState) {
								return function (prUrl) {
									return function (prs) {
										return {cX: createdOn, iy: mergedOn, d5: prId, d6: prState, d7: prUrl, bx: prs, eg: repo, j6: rowType, eK: title, kT: user};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Generated$Types$ChurnFile = 13;
var $author$project$Generated$Types$File = 1;
var $author$project$Generated$Types$GrandTotal = 4;
var $author$project$Generated$Types$LocVelocity = 12;
var $author$project$Generated$Types$MonthlyTrend = 11;
var $author$project$Generated$Types$OpenFile = 7;
var $author$project$Generated$Types$OpenGrandTotal = 10;
var $author$project$Generated$Types$OpenSubtotal = 8;
var $author$project$Generated$Types$OpenTotal = 9;
var $author$project$Generated$Types$Subtotal = 2;
var $author$project$Generated$Types$Total = 3;
var $elm$json$Json$Decode$fail = _Json_fail;
var $author$project$Generated$Types$rowTypeDecoder = $elm$json$Json$Decode$oneOf(
	_List_fromArray(
		[
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'pr') {
					return $elm$json$Json$Decode$succeed(0);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'file') {
					return $elm$json$Json$Decode$succeed(1);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'subtotal') {
					return $elm$json$Json$Decode$succeed(2);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'total') {
					return $elm$json$Json$Decode$succeed(3);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'grand_total') {
					return $elm$json$Json$Decode$succeed(4);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'module') {
					return $elm$json$Json$Decode$succeed(5);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'open_pr') {
					return $elm$json$Json$Decode$succeed(6);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'open_file') {
					return $elm$json$Json$Decode$succeed(7);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'open_subtotal') {
					return $elm$json$Json$Decode$succeed(8);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'open_total') {
					return $elm$json$Json$Decode$succeed(9);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'open_grand_total') {
					return $elm$json$Json$Decode$succeed(10);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'monthly_trend') {
					return $elm$json$Json$Decode$succeed(11);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'loc_velocity') {
					return $elm$json$Json$Decode$succeed(12);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string),
			A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				if (x === 'churn_file') {
					return $elm$json$Json$Decode$succeed(13);
				} else {
					var unexpected = x;
					return $elm$json$Json$Decode$fail('Unexpected variant ' + unexpected);
				}
			},
			$elm$json$Json$Decode$string)
		]));
var $author$project$Generated$Types$prIdentityDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2(
				$elm$json$Json$Decode$field,
				'prs',
				$elm$json$Json$Decode$nullable($elm$json$Json$Decode$int)));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2(
					$elm$json$Json$Decode$field,
					'pr_url',
					$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2(
						$elm$json$Json$Decode$field,
						'pr_state',
						$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2(
							$elm$json$Json$Decode$field,
							'merged_on',
							$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2(
								$elm$json$Json$Decode$field,
								'created_on',
								$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2(
									$elm$json$Json$Decode$field,
									'title',
									$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)));
						},
						A2(
							$elm$json$Json$Decode$andThen,
							function (x) {
								return A2(
									$elm$json$Json$Decode$map,
									x,
									A2(
										$elm$json$Json$Decode$field,
										'pr_id',
										$elm$json$Json$Decode$nullable($elm$json$Json$Decode$int)));
							},
							A2(
								$elm$json$Json$Decode$andThen,
								function (x) {
									return A2(
										$elm$json$Json$Decode$map,
										x,
										A2($elm$json$Json$Decode$field, 'repo', $elm$json$Json$Decode$string));
								},
								A2(
									$elm$json$Json$Decode$andThen,
									function (x) {
										return A2(
											$elm$json$Json$Decode$map,
											x,
											A2($elm$json$Json$Decode$field, 'user', $elm$json$Json$Decode$string));
									},
									A2(
										$elm$json$Json$Decode$andThen,
										function (x) {
											return A2(
												$elm$json$Json$Decode$map,
												x,
												A2($elm$json$Json$Decode$field, 'row_type', $author$project$Generated$Types$rowTypeDecoder));
										},
										$elm$json$Json$Decode$succeed($author$project$Generated$Types$PrIdentity)))))))))));
var $author$project$Generated$Types$RowLineCounts = F3(
	function (total, breakdown, lineStats) {
		return {cG: breakdown, hv: lineStats, kI: total};
	});
var $author$project$Generated$Types$BreakdownCounts = F4(
	function (_new, modified, test, production) {
		return {iD: modified, i6: _new, jQ: production, kp: test};
	});
var $author$project$Generated$Types$LineDelta = F2(
	function (added, removed) {
		return {cx: added, ee: removed};
	});
var $author$project$Generated$Types$lineDeltaDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'removed', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'added', $elm$json$Json$Decode$int));
		},
		$elm$json$Json$Decode$succeed($author$project$Generated$Types$LineDelta)));
var $author$project$Generated$Types$breakdownCountsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'production', $author$project$Generated$Types$lineDeltaDecoder));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'test', $author$project$Generated$Types$lineDeltaDecoder));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'modified', $author$project$Generated$Types$lineDeltaDecoder));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'new', $author$project$Generated$Types$lineDeltaDecoder));
				},
				$elm$json$Json$Decode$succeed($author$project$Generated$Types$BreakdownCounts)))));
var $author$project$Generated$Types$LineCounts = F6(
	function (commentAdded, commentRemoved, sourceAdded, sourceRemoved, blankAdded, blankRemoved) {
		return {fj: blankAdded, fk: blankRemoved, fG: commentAdded, fI: commentRemoved, kc: sourceAdded, kd: sourceRemoved};
	});
var $author$project$Generated$Types$lineCountsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'blank_removed', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'blank_added', $elm$json$Json$Decode$int));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'source_removed', $elm$json$Json$Decode$int));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'source_added', $elm$json$Json$Decode$int));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'comment_removed', $elm$json$Json$Decode$int));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2($elm$json$Json$Decode$field, 'comment_added', $elm$json$Json$Decode$int));
						},
						$elm$json$Json$Decode$succeed($author$project$Generated$Types$LineCounts)))))));
var $author$project$Generated$Types$rowLineCountsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2(
				$elm$json$Json$Decode$field,
				'line_stats',
				$elm$json$Json$Decode$nullable($author$project$Generated$Types$lineCountsDecoder)));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2(
					$elm$json$Json$Decode$field,
					'breakdown',
					$elm$json$Json$Decode$nullable($author$project$Generated$Types$breakdownCountsDecoder)));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'total', $author$project$Generated$Types$lineTotalDecoder));
			},
			$elm$json$Json$Decode$succeed($author$project$Generated$Types$RowLineCounts))));
var $author$project$Generated$Types$SummaryTotals = F2(
	function (delivered, closed) {
		return {cJ: closed, c8: delivered};
	});
var $author$project$Generated$Types$EffortTotals = F2(
	function (prs, lines) {
		return {dA: lines, bx: prs};
	});
var $author$project$Generated$Types$effortTotalsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'lines', $author$project$Generated$Types$lineTotalDecoder));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'prs', $elm$json$Json$Decode$int));
		},
		$elm$json$Json$Decode$succeed($author$project$Generated$Types$EffortTotals)));
var $author$project$Generated$Types$summaryTotalsDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'closed', $author$project$Generated$Types$effortTotalsDecoder));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'delivered', $author$project$Generated$Types$effortTotalsDecoder));
		},
		$elm$json$Json$Decode$succeed($author$project$Generated$Types$SummaryTotals)));
var $author$project$Generated$Types$WeightedLocInfo = F4(
	function (status, pointsAdded, pointsRemoved, breakdown) {
		return {cG: breakdown, jK: pointsAdded, jL: pointsRemoved, eA: status};
	});
var $author$project$Generated$Types$WeightedLocBreakdown = function (addedPoints) {
	return function (removedPoints) {
		return function (formattingPoints) {
			return function (lowPoints) {
				return function (mediumLowPoints) {
					return function (mediumHighPoints) {
						return function (highPoints) {
							return function (movePoints) {
								return function (copyPoints) {
									return function (newPoints) {
										return function (productionPoints) {
											return function (testPoints) {
												return function (commentPoints) {
													return function (docPoints) {
														return function (traceabilityPoints) {
															return function (traceabilityAddedRemovedCount) {
																return function (traceabilityRelocatedCount) {
																	return function (formattingProduction) {
																		return function (formattingTest) {
																			return function (formattingComment) {
																				return function (formattingDoc) {
																					return function (lowProduction) {
																						return function (lowTest) {
																							return function (lowComment) {
																								return function (lowDoc) {
																									return function (mediumLowProduction) {
																										return function (mediumLowTest) {
																											return function (mediumLowComment) {
																												return function (mediumLowDoc) {
																													return function (mediumHighProduction) {
																														return function (mediumHighTest) {
																															return function (mediumHighComment) {
																																return function (mediumHighDoc) {
																																	return function (highProduction) {
																																		return function (highTest) {
																																			return function (highComment) {
																																				return function (highDoc) {
																																					return function (moveProduction) {
																																						return function (moveTest) {
																																							return function (moveComment) {
																																								return function (moveDoc) {
																																									return function (copyProduction) {
																																										return function (copyTest) {
																																											return function (copyComment) {
																																												return function (copyDoc) {
																																													return function (newProduction) {
																																														return function (newTest) {
																																															return function (newComment) {
																																																return function (newDoc) {
																																																	return function (formattingPlainProduction) {
																																																		return function (formattingPlainTest) {
																																																			return function (formattingPlainComment) {
																																																				return function (formattingPlainDoc) {
																																																					return function (formattingBranchProduction) {
																																																						return function (formattingBranchTest) {
																																																							return function (formattingBranchComment) {
																																																								return function (formattingBranchDoc) {
																																																									return function (formattingNestedProduction) {
																																																										return function (formattingNestedTest) {
																																																											return function (formattingNestedComment) {
																																																												return function (formattingNestedDoc) {
																																																													return function (lowPlainProduction) {
																																																														return function (lowPlainTest) {
																																																															return function (lowPlainComment) {
																																																																return function (lowPlainDoc) {
																																																																	return function (lowBranchProduction) {
																																																																		return function (lowBranchTest) {
																																																																			return function (lowBranchComment) {
																																																																				return function (lowBranchDoc) {
																																																																					return function (lowNestedProduction) {
																																																																						return function (lowNestedTest) {
																																																																							return function (lowNestedComment) {
																																																																								return function (lowNestedDoc) {
																																																																									return function (mediumLowPlainProduction) {
																																																																										return function (mediumLowPlainTest) {
																																																																											return function (mediumLowPlainComment) {
																																																																												return function (mediumLowPlainDoc) {
																																																																													return function (mediumLowBranchProduction) {
																																																																														return function (mediumLowBranchTest) {
																																																																															return function (mediumLowBranchComment) {
																																																																																return function (mediumLowBranchDoc) {
																																																																																	return function (mediumLowNestedProduction) {
																																																																																		return function (mediumLowNestedTest) {
																																																																																			return function (mediumLowNestedComment) {
																																																																																				return function (mediumLowNestedDoc) {
																																																																																					return function (mediumHighPlainProduction) {
																																																																																						return function (mediumHighPlainTest) {
																																																																																							return function (mediumHighPlainComment) {
																																																																																								return function (mediumHighPlainDoc) {
																																																																																									return function (mediumHighBranchProduction) {
																																																																																										return function (mediumHighBranchTest) {
																																																																																											return function (mediumHighBranchComment) {
																																																																																												return function (mediumHighBranchDoc) {
																																																																																													return function (mediumHighNestedProduction) {
																																																																																														return function (mediumHighNestedTest) {
																																																																																															return function (mediumHighNestedComment) {
																																																																																																return function (mediumHighNestedDoc) {
																																																																																																	return function (highPlainProduction) {
																																																																																																		return function (highPlainTest) {
																																																																																																			return function (highPlainComment) {
																																																																																																				return function (highPlainDoc) {
																																																																																																					return function (highBranchProduction) {
																																																																																																						return function (highBranchTest) {
																																																																																																							return function (highBranchComment) {
																																																																																																								return function (highBranchDoc) {
																																																																																																									return function (highNestedProduction) {
																																																																																																										return function (highNestedTest) {
																																																																																																											return function (highNestedComment) {
																																																																																																												return function (highNestedDoc) {
																																																																																																													return function (movePlainProduction) {
																																																																																																														return function (movePlainTest) {
																																																																																																															return function (movePlainComment) {
																																																																																																																return function (movePlainDoc) {
																																																																																																																	return function (moveBranchProduction) {
																																																																																																																		return function (moveBranchTest) {
																																																																																																																			return function (moveBranchComment) {
																																																																																																																				return function (moveBranchDoc) {
																																																																																																																					return function (moveNestedProduction) {
																																																																																																																						return function (moveNestedTest) {
																																																																																																																							return function (moveNestedComment) {
																																																																																																																								return function (moveNestedDoc) {
																																																																																																																									return function (copyPlainProduction) {
																																																																																																																										return function (copyPlainTest) {
																																																																																																																											return function (copyPlainComment) {
																																																																																																																												return function (copyPlainDoc) {
																																																																																																																													return function (copyBranchProduction) {
																																																																																																																														return function (copyBranchTest) {
																																																																																																																															return function (copyBranchComment) {
																																																																																																																																return function (copyBranchDoc) {
																																																																																																																																	return function (copyNestedProduction) {
																																																																																																																																		return function (copyNestedTest) {
																																																																																																																																			return function (copyNestedComment) {
																																																																																																																																				return function (copyNestedDoc) {
																																																																																																																																					return function (newPlainProduction) {
																																																																																																																																						return function (newPlainTest) {
																																																																																																																																							return function (newPlainComment) {
																																																																																																																																								return function (newPlainDoc) {
																																																																																																																																									return function (newBranchProduction) {
																																																																																																																																										return function (newBranchTest) {
																																																																																																																																											return function (newBranchComment) {
																																																																																																																																												return function (newBranchDoc) {
																																																																																																																																													return function (newNestedProduction) {
																																																																																																																																														return function (newNestedTest) {
																																																																																																																																															return function (newNestedComment) {
																																																																																																																																																return function (newNestedDoc) {
																																																																																																																																																	return function (formattingNeutralComment) {
																																																																																																																																																		return function (formattingNeutralDoc) {
																																																																																																																																																			return function (formattingNeutralCode) {
																																																																																																																																																				return function (lowNeutralComment) {
																																																																																																																																																					return function (lowNeutralDoc) {
																																																																																																																																																						return function (lowNeutralCode) {
																																																																																																																																																							return function (mediumLowNeutralComment) {
																																																																																																																																																								return function (mediumLowNeutralDoc) {
																																																																																																																																																									return function (mediumLowNeutralCode) {
																																																																																																																																																										return function (mediumHighNeutralComment) {
																																																																																																																																																											return function (mediumHighNeutralDoc) {
																																																																																																																																																												return function (mediumHighNeutralCode) {
																																																																																																																																																													return function (highNeutralComment) {
																																																																																																																																																														return function (highNeutralDoc) {
																																																																																																																																																															return function (highNeutralCode) {
																																																																																																																																																																return function (moveNeutralComment) {
																																																																																																																																																																	return function (moveNeutralDoc) {
																																																																																																																																																																		return function (moveNeutralCode) {
																																																																																																																																																																			return function (copyNeutralComment) {
																																																																																																																																																																				return function (copyNeutralDoc) {
																																																																																																																																																																					return function (copyNeutralCode) {
																																																																																																																																																																						return function (newNeutralComment) {
																																																																																																																																																																							return function (newNeutralDoc) {
																																																																																																																																																																								return function (newNeutralCode) {
																																																																																																																																																																									return function (movedLines) {
																																																																																																																																																																										return function (movedLinesCrossPr) {
																																																																																																																																																																											return function (copiedLines) {
																																																																																																																																																																												return function (prTouchedLines) {
																																																																																																																																																																													return {e9: addedPoints, fH: commentPoints, fP: copiedLines, fQ: copyBranchComment, fR: copyBranchDoc, fS: copyBranchProduction, fT: copyBranchTest, fU: copyComment, fV: copyDoc, fW: copyNestedComment, fX: copyNestedDoc, fY: copyNestedProduction, fZ: copyNestedTest, f_: copyNeutralCode, f$: copyNeutralComment, f0: copyNeutralDoc, f1: copyPlainComment, f2: copyPlainDoc, f3: copyPlainProduction, f4: copyPlainTest, f5: copyPoints, f6: copyProduction, f7: copyTest, gh: docPoints, gz: formattingBranchComment, gA: formattingBranchDoc, gB: formattingBranchProduction, gC: formattingBranchTest, gD: formattingComment, gE: formattingDoc, gF: formattingNestedComment, gG: formattingNestedDoc, gH: formattingNestedProduction, gI: formattingNestedTest, gJ: formattingNeutralCode, gK: formattingNeutralComment, gL: formattingNeutralDoc, gM: formattingPlainComment, gN: formattingPlainDoc, gO: formattingPlainProduction, gP: formattingPlainTest, gQ: formattingPoints, gR: formattingProduction, gS: formattingTest, gV: highBranchComment, gW: highBranchDoc, gX: highBranchProduction, gY: highBranchTest, gZ: highComment, g_: highDoc, g$: highNestedComment, g0: highNestedDoc, g1: highNestedProduction, g2: highNestedTest, g3: highNeutralCode, g4: highNeutralComment, g5: highNeutralDoc, g6: highPlainComment, g7: highPlainDoc, g8: highPlainProduction, g9: highPlainTest, ha: highPoints, hb: highProduction, hc: highTest, hA: lowBranchComment, hB: lowBranchDoc, hC: lowBranchProduction, hD: lowBranchTest, hE: lowComment, hF: lowDoc, hG: lowNestedComment, hH: lowNestedDoc, hI: lowNestedProduction, hJ: lowNestedTest, hK: lowNeutralCode, hL: lowNeutralComment, hM: lowNeutralDoc, hN: lowPlainComment, hO: lowPlainDoc, hP: lowPlainProduction, hQ: lowPlainTest, hR: lowPoints, hS: lowProduction, hT: lowTest, hW: mediumHighBranchComment, hX: mediumHighBranchDoc, hY: mediumHighBranchProduction, hZ: mediumHighBranchTest, h_: mediumHighComment, h$: mediumHighDoc, h0: mediumHighNestedComment, h1: mediumHighNestedDoc, h2: mediumHighNestedProduction, h3: mediumHighNestedTest, h4: mediumHighNeutralCode, h5: mediumHighNeutralComment, h6: mediumHighNeutralDoc, h7: mediumHighPlainComment, h8: mediumHighPlainDoc, h9: mediumHighPlainProduction, ia: mediumHighPlainTest, ib: mediumHighPoints, ic: mediumHighProduction, id: mediumHighTest, ie: mediumLowBranchComment, $8: mediumLowBranchDoc, ig: mediumLowBranchProduction, ih: mediumLowBranchTest, ii: mediumLowComment, ij: mediumLowDoc, ik: mediumLowNestedComment, il: mediumLowNestedDoc, im: mediumLowNestedProduction, $9: mediumLowNestedTest, io: mediumLowNeutralCode, ip: mediumLowNeutralComment, iq: mediumLowNeutralDoc, ir: mediumLowPlainComment, is: mediumLowPlainDoc, it: mediumLowPlainProduction, iu: mediumLowPlainTest, iv: mediumLowPoints, iw: mediumLowProduction, ix: mediumLowTest, iH: moveBranchComment, iI: moveBranchDoc, iJ: moveBranchProduction, iK: moveBranchTest, iL: moveComment, iM: moveDoc, iN: moveNestedComment, iO: moveNestedDoc, iP: moveNestedProduction, iQ: moveNestedTest, iR: moveNeutralCode, iS: moveNeutralComment, iT: moveNeutralDoc, iU: movePlainComment, iV: movePlainDoc, iW: movePlainProduction, iX: movePlainTest, iY: movePoints, iZ: moveProduction, i_: moveTest, i$: movedLines, i0: movedLinesCrossPr, i7: newBranchComment, i8: newBranchDoc, i9: newBranchProduction, ja: newBranchTest, jb: newComment, jc: newDoc, jd: newNestedComment, je: newNestedDoc, jf: newNestedProduction, jg: newNestedTest, jh: newNeutralCode, ji: newNeutralComment, jj: newNeutralDoc, jk: newPlainComment, jl: newPlainDoc, jm: newPlainProduction, jn: newPlainTest, jo: newPoints, jp: newProduction, jq: newTest, jN: prTouchedLines, jS: productionPoints, jZ: removedPoints, kr: testPoints, kL: traceabilityAddedRemovedCount, kM: traceabilityPoints, kN: traceabilityRelocatedCount};
																																																																																																																																																																												};
																																																																																																																																																																											};
																																																																																																																																																																										};
																																																																																																																																																																									};
																																																																																																																																																																								};
																																																																																																																																																																							};
																																																																																																																																																																						};
																																																																																																																																																																					};
																																																																																																																																																																				};
																																																																																																																																																																			};
																																																																																																																																																																		};
																																																																																																																																																																	};
																																																																																																																																																																};
																																																																																																																																																															};
																																																																																																																																																														};
																																																																																																																																																													};
																																																																																																																																																												};
																																																																																																																																																											};
																																																																																																																																																										};
																																																																																																																																																									};
																																																																																																																																																								};
																																																																																																																																																							};
																																																																																																																																																						};
																																																																																																																																																					};
																																																																																																																																																				};
																																																																																																																																																			};
																																																																																																																																																		};
																																																																																																																																																	};
																																																																																																																																																};
																																																																																																																																															};
																																																																																																																																														};
																																																																																																																																													};
																																																																																																																																												};
																																																																																																																																											};
																																																																																																																																										};
																																																																																																																																									};
																																																																																																																																								};
																																																																																																																																							};
																																																																																																																																						};
																																																																																																																																					};
																																																																																																																																				};
																																																																																																																																			};
																																																																																																																																		};
																																																																																																																																	};
																																																																																																																																};
																																																																																																																															};
																																																																																																																														};
																																																																																																																													};
																																																																																																																												};
																																																																																																																											};
																																																																																																																										};
																																																																																																																									};
																																																																																																																								};
																																																																																																																							};
																																																																																																																						};
																																																																																																																					};
																																																																																																																				};
																																																																																																																			};
																																																																																																																		};
																																																																																																																	};
																																																																																																																};
																																																																																																															};
																																																																																																														};
																																																																																																													};
																																																																																																												};
																																																																																																											};
																																																																																																										};
																																																																																																									};
																																																																																																								};
																																																																																																							};
																																																																																																						};
																																																																																																					};
																																																																																																				};
																																																																																																			};
																																																																																																		};
																																																																																																	};
																																																																																																};
																																																																																															};
																																																																																														};
																																																																																													};
																																																																																												};
																																																																																											};
																																																																																										};
																																																																																									};
																																																																																								};
																																																																																							};
																																																																																						};
																																																																																					};
																																																																																				};
																																																																																			};
																																																																																		};
																																																																																	};
																																																																																};
																																																																															};
																																																																														};
																																																																													};
																																																																												};
																																																																											};
																																																																										};
																																																																									};
																																																																								};
																																																																							};
																																																																						};
																																																																					};
																																																																				};
																																																																			};
																																																																		};
																																																																	};
																																																																};
																																																															};
																																																														};
																																																													};
																																																												};
																																																											};
																																																										};
																																																									};
																																																								};
																																																							};
																																																						};
																																																					};
																																																				};
																																																			};
																																																		};
																																																	};
																																																};
																																															};
																																														};
																																													};
																																												};
																																											};
																																										};
																																									};
																																								};
																																							};
																																						};
																																					};
																																				};
																																			};
																																		};
																																	};
																																};
																															};
																														};
																													};
																												};
																											};
																										};
																									};
																								};
																							};
																						};
																					};
																				};
																			};
																		};
																	};
																};
															};
														};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Generated$Types$weightedLocBreakdownDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'pr_touched_lines', $elm$json$Json$Decode$int));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'copied_lines', $elm$json$Json$Decode$int));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'moved_lines_cross_pr', $elm$json$Json$Decode$int));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'moved_lines', $elm$json$Json$Decode$int));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'new_neutral_code', $elm$json$Json$Decode$float));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2($elm$json$Json$Decode$field, 'new_neutral_doc', $elm$json$Json$Decode$float));
						},
						A2(
							$elm$json$Json$Decode$andThen,
							function (x) {
								return A2(
									$elm$json$Json$Decode$map,
									x,
									A2($elm$json$Json$Decode$field, 'new_neutral_comment', $elm$json$Json$Decode$float));
							},
							A2(
								$elm$json$Json$Decode$andThen,
								function (x) {
									return A2(
										$elm$json$Json$Decode$map,
										x,
										A2($elm$json$Json$Decode$field, 'copy_neutral_code', $elm$json$Json$Decode$float));
								},
								A2(
									$elm$json$Json$Decode$andThen,
									function (x) {
										return A2(
											$elm$json$Json$Decode$map,
											x,
											A2($elm$json$Json$Decode$field, 'copy_neutral_doc', $elm$json$Json$Decode$float));
									},
									A2(
										$elm$json$Json$Decode$andThen,
										function (x) {
											return A2(
												$elm$json$Json$Decode$map,
												x,
												A2($elm$json$Json$Decode$field, 'copy_neutral_comment', $elm$json$Json$Decode$float));
										},
										A2(
											$elm$json$Json$Decode$andThen,
											function (x) {
												return A2(
													$elm$json$Json$Decode$map,
													x,
													A2($elm$json$Json$Decode$field, 'move_neutral_code', $elm$json$Json$Decode$float));
											},
											A2(
												$elm$json$Json$Decode$andThen,
												function (x) {
													return A2(
														$elm$json$Json$Decode$map,
														x,
														A2($elm$json$Json$Decode$field, 'move_neutral_doc', $elm$json$Json$Decode$float));
												},
												A2(
													$elm$json$Json$Decode$andThen,
													function (x) {
														return A2(
															$elm$json$Json$Decode$map,
															x,
															A2($elm$json$Json$Decode$field, 'move_neutral_comment', $elm$json$Json$Decode$float));
													},
													A2(
														$elm$json$Json$Decode$andThen,
														function (x) {
															return A2(
																$elm$json$Json$Decode$map,
																x,
																A2($elm$json$Json$Decode$field, 'high_neutral_code', $elm$json$Json$Decode$float));
														},
														A2(
															$elm$json$Json$Decode$andThen,
															function (x) {
																return A2(
																	$elm$json$Json$Decode$map,
																	x,
																	A2($elm$json$Json$Decode$field, 'high_neutral_doc', $elm$json$Json$Decode$float));
															},
															A2(
																$elm$json$Json$Decode$andThen,
																function (x) {
																	return A2(
																		$elm$json$Json$Decode$map,
																		x,
																		A2($elm$json$Json$Decode$field, 'high_neutral_comment', $elm$json$Json$Decode$float));
																},
																A2(
																	$elm$json$Json$Decode$andThen,
																	function (x) {
																		return A2(
																			$elm$json$Json$Decode$map,
																			x,
																			A2($elm$json$Json$Decode$field, 'medium_high_neutral_code', $elm$json$Json$Decode$float));
																	},
																	A2(
																		$elm$json$Json$Decode$andThen,
																		function (x) {
																			return A2(
																				$elm$json$Json$Decode$map,
																				x,
																				A2($elm$json$Json$Decode$field, 'medium_high_neutral_doc', $elm$json$Json$Decode$float));
																		},
																		A2(
																			$elm$json$Json$Decode$andThen,
																			function (x) {
																				return A2(
																					$elm$json$Json$Decode$map,
																					x,
																					A2($elm$json$Json$Decode$field, 'medium_high_neutral_comment', $elm$json$Json$Decode$float));
																			},
																			A2(
																				$elm$json$Json$Decode$andThen,
																				function (x) {
																					return A2(
																						$elm$json$Json$Decode$map,
																						x,
																						A2($elm$json$Json$Decode$field, 'medium_low_neutral_code', $elm$json$Json$Decode$float));
																				},
																				A2(
																					$elm$json$Json$Decode$andThen,
																					function (x) {
																						return A2(
																							$elm$json$Json$Decode$map,
																							x,
																							A2($elm$json$Json$Decode$field, 'medium_low_neutral_doc', $elm$json$Json$Decode$float));
																					},
																					A2(
																						$elm$json$Json$Decode$andThen,
																						function (x) {
																							return A2(
																								$elm$json$Json$Decode$map,
																								x,
																								A2($elm$json$Json$Decode$field, 'medium_low_neutral_comment', $elm$json$Json$Decode$float));
																						},
																						A2(
																							$elm$json$Json$Decode$andThen,
																							function (x) {
																								return A2(
																									$elm$json$Json$Decode$map,
																									x,
																									A2($elm$json$Json$Decode$field, 'low_neutral_code', $elm$json$Json$Decode$float));
																							},
																							A2(
																								$elm$json$Json$Decode$andThen,
																								function (x) {
																									return A2(
																										$elm$json$Json$Decode$map,
																										x,
																										A2($elm$json$Json$Decode$field, 'low_neutral_doc', $elm$json$Json$Decode$float));
																								},
																								A2(
																									$elm$json$Json$Decode$andThen,
																									function (x) {
																										return A2(
																											$elm$json$Json$Decode$map,
																											x,
																											A2($elm$json$Json$Decode$field, 'low_neutral_comment', $elm$json$Json$Decode$float));
																									},
																									A2(
																										$elm$json$Json$Decode$andThen,
																										function (x) {
																											return A2(
																												$elm$json$Json$Decode$map,
																												x,
																												A2($elm$json$Json$Decode$field, 'formatting_neutral_code', $elm$json$Json$Decode$float));
																										},
																										A2(
																											$elm$json$Json$Decode$andThen,
																											function (x) {
																												return A2(
																													$elm$json$Json$Decode$map,
																													x,
																													A2($elm$json$Json$Decode$field, 'formatting_neutral_doc', $elm$json$Json$Decode$float));
																											},
																											A2(
																												$elm$json$Json$Decode$andThen,
																												function (x) {
																													return A2(
																														$elm$json$Json$Decode$map,
																														x,
																														A2($elm$json$Json$Decode$field, 'formatting_neutral_comment', $elm$json$Json$Decode$float));
																												},
																												A2(
																													$elm$json$Json$Decode$andThen,
																													function (x) {
																														return A2(
																															$elm$json$Json$Decode$map,
																															x,
																															A2($elm$json$Json$Decode$field, 'new_nested_doc', $elm$json$Json$Decode$float));
																													},
																													A2(
																														$elm$json$Json$Decode$andThen,
																														function (x) {
																															return A2(
																																$elm$json$Json$Decode$map,
																																x,
																																A2($elm$json$Json$Decode$field, 'new_nested_comment', $elm$json$Json$Decode$float));
																														},
																														A2(
																															$elm$json$Json$Decode$andThen,
																															function (x) {
																																return A2(
																																	$elm$json$Json$Decode$map,
																																	x,
																																	A2($elm$json$Json$Decode$field, 'new_nested_test', $elm$json$Json$Decode$float));
																															},
																															A2(
																																$elm$json$Json$Decode$andThen,
																																function (x) {
																																	return A2(
																																		$elm$json$Json$Decode$map,
																																		x,
																																		A2($elm$json$Json$Decode$field, 'new_nested_production', $elm$json$Json$Decode$float));
																																},
																																A2(
																																	$elm$json$Json$Decode$andThen,
																																	function (x) {
																																		return A2(
																																			$elm$json$Json$Decode$map,
																																			x,
																																			A2($elm$json$Json$Decode$field, 'new_branch_doc', $elm$json$Json$Decode$float));
																																	},
																																	A2(
																																		$elm$json$Json$Decode$andThen,
																																		function (x) {
																																			return A2(
																																				$elm$json$Json$Decode$map,
																																				x,
																																				A2($elm$json$Json$Decode$field, 'new_branch_comment', $elm$json$Json$Decode$float));
																																		},
																																		A2(
																																			$elm$json$Json$Decode$andThen,
																																			function (x) {
																																				return A2(
																																					$elm$json$Json$Decode$map,
																																					x,
																																					A2($elm$json$Json$Decode$field, 'new_branch_test', $elm$json$Json$Decode$float));
																																			},
																																			A2(
																																				$elm$json$Json$Decode$andThen,
																																				function (x) {
																																					return A2(
																																						$elm$json$Json$Decode$map,
																																						x,
																																						A2($elm$json$Json$Decode$field, 'new_branch_production', $elm$json$Json$Decode$float));
																																				},
																																				A2(
																																					$elm$json$Json$Decode$andThen,
																																					function (x) {
																																						return A2(
																																							$elm$json$Json$Decode$map,
																																							x,
																																							A2($elm$json$Json$Decode$field, 'new_plain_doc', $elm$json$Json$Decode$float));
																																					},
																																					A2(
																																						$elm$json$Json$Decode$andThen,
																																						function (x) {
																																							return A2(
																																								$elm$json$Json$Decode$map,
																																								x,
																																								A2($elm$json$Json$Decode$field, 'new_plain_comment', $elm$json$Json$Decode$float));
																																						},
																																						A2(
																																							$elm$json$Json$Decode$andThen,
																																							function (x) {
																																								return A2(
																																									$elm$json$Json$Decode$map,
																																									x,
																																									A2($elm$json$Json$Decode$field, 'new_plain_test', $elm$json$Json$Decode$float));
																																							},
																																							A2(
																																								$elm$json$Json$Decode$andThen,
																																								function (x) {
																																									return A2(
																																										$elm$json$Json$Decode$map,
																																										x,
																																										A2($elm$json$Json$Decode$field, 'new_plain_production', $elm$json$Json$Decode$float));
																																								},
																																								A2(
																																									$elm$json$Json$Decode$andThen,
																																									function (x) {
																																										return A2(
																																											$elm$json$Json$Decode$map,
																																											x,
																																											A2($elm$json$Json$Decode$field, 'copy_nested_doc', $elm$json$Json$Decode$float));
																																									},
																																									A2(
																																										$elm$json$Json$Decode$andThen,
																																										function (x) {
																																											return A2(
																																												$elm$json$Json$Decode$map,
																																												x,
																																												A2($elm$json$Json$Decode$field, 'copy_nested_comment', $elm$json$Json$Decode$float));
																																										},
																																										A2(
																																											$elm$json$Json$Decode$andThen,
																																											function (x) {
																																												return A2(
																																													$elm$json$Json$Decode$map,
																																													x,
																																													A2($elm$json$Json$Decode$field, 'copy_nested_test', $elm$json$Json$Decode$float));
																																											},
																																											A2(
																																												$elm$json$Json$Decode$andThen,
																																												function (x) {
																																													return A2(
																																														$elm$json$Json$Decode$map,
																																														x,
																																														A2($elm$json$Json$Decode$field, 'copy_nested_production', $elm$json$Json$Decode$float));
																																												},
																																												A2(
																																													$elm$json$Json$Decode$andThen,
																																													function (x) {
																																														return A2(
																																															$elm$json$Json$Decode$map,
																																															x,
																																															A2($elm$json$Json$Decode$field, 'copy_branch_doc', $elm$json$Json$Decode$float));
																																													},
																																													A2(
																																														$elm$json$Json$Decode$andThen,
																																														function (x) {
																																															return A2(
																																																$elm$json$Json$Decode$map,
																																																x,
																																																A2($elm$json$Json$Decode$field, 'copy_branch_comment', $elm$json$Json$Decode$float));
																																														},
																																														A2(
																																															$elm$json$Json$Decode$andThen,
																																															function (x) {
																																																return A2(
																																																	$elm$json$Json$Decode$map,
																																																	x,
																																																	A2($elm$json$Json$Decode$field, 'copy_branch_test', $elm$json$Json$Decode$float));
																																															},
																																															A2(
																																																$elm$json$Json$Decode$andThen,
																																																function (x) {
																																																	return A2(
																																																		$elm$json$Json$Decode$map,
																																																		x,
																																																		A2($elm$json$Json$Decode$field, 'copy_branch_production', $elm$json$Json$Decode$float));
																																																},
																																																A2(
																																																	$elm$json$Json$Decode$andThen,
																																																	function (x) {
																																																		return A2(
																																																			$elm$json$Json$Decode$map,
																																																			x,
																																																			A2($elm$json$Json$Decode$field, 'copy_plain_doc', $elm$json$Json$Decode$float));
																																																	},
																																																	A2(
																																																		$elm$json$Json$Decode$andThen,
																																																		function (x) {
																																																			return A2(
																																																				$elm$json$Json$Decode$map,
																																																				x,
																																																				A2($elm$json$Json$Decode$field, 'copy_plain_comment', $elm$json$Json$Decode$float));
																																																		},
																																																		A2(
																																																			$elm$json$Json$Decode$andThen,
																																																			function (x) {
																																																				return A2(
																																																					$elm$json$Json$Decode$map,
																																																					x,
																																																					A2($elm$json$Json$Decode$field, 'copy_plain_test', $elm$json$Json$Decode$float));
																																																			},
																																																			A2(
																																																				$elm$json$Json$Decode$andThen,
																																																				function (x) {
																																																					return A2(
																																																						$elm$json$Json$Decode$map,
																																																						x,
																																																						A2($elm$json$Json$Decode$field, 'copy_plain_production', $elm$json$Json$Decode$float));
																																																				},
																																																				A2(
																																																					$elm$json$Json$Decode$andThen,
																																																					function (x) {
																																																						return A2(
																																																							$elm$json$Json$Decode$map,
																																																							x,
																																																							A2($elm$json$Json$Decode$field, 'move_nested_doc', $elm$json$Json$Decode$float));
																																																					},
																																																					A2(
																																																						$elm$json$Json$Decode$andThen,
																																																						function (x) {
																																																							return A2(
																																																								$elm$json$Json$Decode$map,
																																																								x,
																																																								A2($elm$json$Json$Decode$field, 'move_nested_comment', $elm$json$Json$Decode$float));
																																																						},
																																																						A2(
																																																							$elm$json$Json$Decode$andThen,
																																																							function (x) {
																																																								return A2(
																																																									$elm$json$Json$Decode$map,
																																																									x,
																																																									A2($elm$json$Json$Decode$field, 'move_nested_test', $elm$json$Json$Decode$float));
																																																							},
																																																							A2(
																																																								$elm$json$Json$Decode$andThen,
																																																								function (x) {
																																																									return A2(
																																																										$elm$json$Json$Decode$map,
																																																										x,
																																																										A2($elm$json$Json$Decode$field, 'move_nested_production', $elm$json$Json$Decode$float));
																																																								},
																																																								A2(
																																																									$elm$json$Json$Decode$andThen,
																																																									function (x) {
																																																										return A2(
																																																											$elm$json$Json$Decode$map,
																																																											x,
																																																											A2($elm$json$Json$Decode$field, 'move_branch_doc', $elm$json$Json$Decode$float));
																																																									},
																																																									A2(
																																																										$elm$json$Json$Decode$andThen,
																																																										function (x) {
																																																											return A2(
																																																												$elm$json$Json$Decode$map,
																																																												x,
																																																												A2($elm$json$Json$Decode$field, 'move_branch_comment', $elm$json$Json$Decode$float));
																																																										},
																																																										A2(
																																																											$elm$json$Json$Decode$andThen,
																																																											function (x) {
																																																												return A2(
																																																													$elm$json$Json$Decode$map,
																																																													x,
																																																													A2($elm$json$Json$Decode$field, 'move_branch_test', $elm$json$Json$Decode$float));
																																																											},
																																																											A2(
																																																												$elm$json$Json$Decode$andThen,
																																																												function (x) {
																																																													return A2(
																																																														$elm$json$Json$Decode$map,
																																																														x,
																																																														A2($elm$json$Json$Decode$field, 'move_branch_production', $elm$json$Json$Decode$float));
																																																												},
																																																												A2(
																																																													$elm$json$Json$Decode$andThen,
																																																													function (x) {
																																																														return A2(
																																																															$elm$json$Json$Decode$map,
																																																															x,
																																																															A2($elm$json$Json$Decode$field, 'move_plain_doc', $elm$json$Json$Decode$float));
																																																													},
																																																													A2(
																																																														$elm$json$Json$Decode$andThen,
																																																														function (x) {
																																																															return A2(
																																																																$elm$json$Json$Decode$map,
																																																																x,
																																																																A2($elm$json$Json$Decode$field, 'move_plain_comment', $elm$json$Json$Decode$float));
																																																														},
																																																														A2(
																																																															$elm$json$Json$Decode$andThen,
																																																															function (x) {
																																																																return A2(
																																																																	$elm$json$Json$Decode$map,
																																																																	x,
																																																																	A2($elm$json$Json$Decode$field, 'move_plain_test', $elm$json$Json$Decode$float));
																																																															},
																																																															A2(
																																																																$elm$json$Json$Decode$andThen,
																																																																function (x) {
																																																																	return A2(
																																																																		$elm$json$Json$Decode$map,
																																																																		x,
																																																																		A2($elm$json$Json$Decode$field, 'move_plain_production', $elm$json$Json$Decode$float));
																																																																},
																																																																A2(
																																																																	$elm$json$Json$Decode$andThen,
																																																																	function (x) {
																																																																		return A2(
																																																																			$elm$json$Json$Decode$map,
																																																																			x,
																																																																			A2($elm$json$Json$Decode$field, 'high_nested_doc', $elm$json$Json$Decode$float));
																																																																	},
																																																																	A2(
																																																																		$elm$json$Json$Decode$andThen,
																																																																		function (x) {
																																																																			return A2(
																																																																				$elm$json$Json$Decode$map,
																																																																				x,
																																																																				A2($elm$json$Json$Decode$field, 'high_nested_comment', $elm$json$Json$Decode$float));
																																																																		},
																																																																		A2(
																																																																			$elm$json$Json$Decode$andThen,
																																																																			function (x) {
																																																																				return A2(
																																																																					$elm$json$Json$Decode$map,
																																																																					x,
																																																																					A2($elm$json$Json$Decode$field, 'high_nested_test', $elm$json$Json$Decode$float));
																																																																			},
																																																																			A2(
																																																																				$elm$json$Json$Decode$andThen,
																																																																				function (x) {
																																																																					return A2(
																																																																						$elm$json$Json$Decode$map,
																																																																						x,
																																																																						A2($elm$json$Json$Decode$field, 'high_nested_production', $elm$json$Json$Decode$float));
																																																																				},
																																																																				A2(
																																																																					$elm$json$Json$Decode$andThen,
																																																																					function (x) {
																																																																						return A2(
																																																																							$elm$json$Json$Decode$map,
																																																																							x,
																																																																							A2($elm$json$Json$Decode$field, 'high_branch_doc', $elm$json$Json$Decode$float));
																																																																					},
																																																																					A2(
																																																																						$elm$json$Json$Decode$andThen,
																																																																						function (x) {
																																																																							return A2(
																																																																								$elm$json$Json$Decode$map,
																																																																								x,
																																																																								A2($elm$json$Json$Decode$field, 'high_branch_comment', $elm$json$Json$Decode$float));
																																																																						},
																																																																						A2(
																																																																							$elm$json$Json$Decode$andThen,
																																																																							function (x) {
																																																																								return A2(
																																																																									$elm$json$Json$Decode$map,
																																																																									x,
																																																																									A2($elm$json$Json$Decode$field, 'high_branch_test', $elm$json$Json$Decode$float));
																																																																							},
																																																																							A2(
																																																																								$elm$json$Json$Decode$andThen,
																																																																								function (x) {
																																																																									return A2(
																																																																										$elm$json$Json$Decode$map,
																																																																										x,
																																																																										A2($elm$json$Json$Decode$field, 'high_branch_production', $elm$json$Json$Decode$float));
																																																																								},
																																																																								A2(
																																																																									$elm$json$Json$Decode$andThen,
																																																																									function (x) {
																																																																										return A2(
																																																																											$elm$json$Json$Decode$map,
																																																																											x,
																																																																											A2($elm$json$Json$Decode$field, 'high_plain_doc', $elm$json$Json$Decode$float));
																																																																									},
																																																																									A2(
																																																																										$elm$json$Json$Decode$andThen,
																																																																										function (x) {
																																																																											return A2(
																																																																												$elm$json$Json$Decode$map,
																																																																												x,
																																																																												A2($elm$json$Json$Decode$field, 'high_plain_comment', $elm$json$Json$Decode$float));
																																																																										},
																																																																										A2(
																																																																											$elm$json$Json$Decode$andThen,
																																																																											function (x) {
																																																																												return A2(
																																																																													$elm$json$Json$Decode$map,
																																																																													x,
																																																																													A2($elm$json$Json$Decode$field, 'high_plain_test', $elm$json$Json$Decode$float));
																																																																											},
																																																																											A2(
																																																																												$elm$json$Json$Decode$andThen,
																																																																												function (x) {
																																																																													return A2(
																																																																														$elm$json$Json$Decode$map,
																																																																														x,
																																																																														A2($elm$json$Json$Decode$field, 'high_plain_production', $elm$json$Json$Decode$float));
																																																																												},
																																																																												A2(
																																																																													$elm$json$Json$Decode$andThen,
																																																																													function (x) {
																																																																														return A2(
																																																																															$elm$json$Json$Decode$map,
																																																																															x,
																																																																															A2($elm$json$Json$Decode$field, 'medium_high_nested_doc', $elm$json$Json$Decode$float));
																																																																													},
																																																																													A2(
																																																																														$elm$json$Json$Decode$andThen,
																																																																														function (x) {
																																																																															return A2(
																																																																																$elm$json$Json$Decode$map,
																																																																																x,
																																																																																A2($elm$json$Json$Decode$field, 'medium_high_nested_comment', $elm$json$Json$Decode$float));
																																																																														},
																																																																														A2(
																																																																															$elm$json$Json$Decode$andThen,
																																																																															function (x) {
																																																																																return A2(
																																																																																	$elm$json$Json$Decode$map,
																																																																																	x,
																																																																																	A2($elm$json$Json$Decode$field, 'medium_high_nested_test', $elm$json$Json$Decode$float));
																																																																															},
																																																																															A2(
																																																																																$elm$json$Json$Decode$andThen,
																																																																																function (x) {
																																																																																	return A2(
																																																																																		$elm$json$Json$Decode$map,
																																																																																		x,
																																																																																		A2($elm$json$Json$Decode$field, 'medium_high_nested_production', $elm$json$Json$Decode$float));
																																																																																},
																																																																																A2(
																																																																																	$elm$json$Json$Decode$andThen,
																																																																																	function (x) {
																																																																																		return A2(
																																																																																			$elm$json$Json$Decode$map,
																																																																																			x,
																																																																																			A2($elm$json$Json$Decode$field, 'medium_high_branch_doc', $elm$json$Json$Decode$float));
																																																																																	},
																																																																																	A2(
																																																																																		$elm$json$Json$Decode$andThen,
																																																																																		function (x) {
																																																																																			return A2(
																																																																																				$elm$json$Json$Decode$map,
																																																																																				x,
																																																																																				A2($elm$json$Json$Decode$field, 'medium_high_branch_comment', $elm$json$Json$Decode$float));
																																																																																		},
																																																																																		A2(
																																																																																			$elm$json$Json$Decode$andThen,
																																																																																			function (x) {
																																																																																				return A2(
																																																																																					$elm$json$Json$Decode$map,
																																																																																					x,
																																																																																					A2($elm$json$Json$Decode$field, 'medium_high_branch_test', $elm$json$Json$Decode$float));
																																																																																			},
																																																																																			A2(
																																																																																				$elm$json$Json$Decode$andThen,
																																																																																				function (x) {
																																																																																					return A2(
																																																																																						$elm$json$Json$Decode$map,
																																																																																						x,
																																																																																						A2($elm$json$Json$Decode$field, 'medium_high_branch_production', $elm$json$Json$Decode$float));
																																																																																				},
																																																																																				A2(
																																																																																					$elm$json$Json$Decode$andThen,
																																																																																					function (x) {
																																																																																						return A2(
																																																																																							$elm$json$Json$Decode$map,
																																																																																							x,
																																																																																							A2($elm$json$Json$Decode$field, 'medium_high_plain_doc', $elm$json$Json$Decode$float));
																																																																																					},
																																																																																					A2(
																																																																																						$elm$json$Json$Decode$andThen,
																																																																																						function (x) {
																																																																																							return A2(
																																																																																								$elm$json$Json$Decode$map,
																																																																																								x,
																																																																																								A2($elm$json$Json$Decode$field, 'medium_high_plain_comment', $elm$json$Json$Decode$float));
																																																																																						},
																																																																																						A2(
																																																																																							$elm$json$Json$Decode$andThen,
																																																																																							function (x) {
																																																																																								return A2(
																																																																																									$elm$json$Json$Decode$map,
																																																																																									x,
																																																																																									A2($elm$json$Json$Decode$field, 'medium_high_plain_test', $elm$json$Json$Decode$float));
																																																																																							},
																																																																																							A2(
																																																																																								$elm$json$Json$Decode$andThen,
																																																																																								function (x) {
																																																																																									return A2(
																																																																																										$elm$json$Json$Decode$map,
																																																																																										x,
																																																																																										A2($elm$json$Json$Decode$field, 'medium_high_plain_production', $elm$json$Json$Decode$float));
																																																																																								},
																																																																																								A2(
																																																																																									$elm$json$Json$Decode$andThen,
																																																																																									function (x) {
																																																																																										return A2(
																																																																																											$elm$json$Json$Decode$map,
																																																																																											x,
																																																																																											A2($elm$json$Json$Decode$field, 'medium_low_nested_doc', $elm$json$Json$Decode$float));
																																																																																									},
																																																																																									A2(
																																																																																										$elm$json$Json$Decode$andThen,
																																																																																										function (x) {
																																																																																											return A2(
																																																																																												$elm$json$Json$Decode$map,
																																																																																												x,
																																																																																												A2($elm$json$Json$Decode$field, 'medium_low_nested_comment', $elm$json$Json$Decode$float));
																																																																																										},
																																																																																										A2(
																																																																																											$elm$json$Json$Decode$andThen,
																																																																																											function (x) {
																																																																																												return A2(
																																																																																													$elm$json$Json$Decode$map,
																																																																																													x,
																																																																																													A2($elm$json$Json$Decode$field, 'medium_low_nested_test', $elm$json$Json$Decode$float));
																																																																																											},
																																																																																											A2(
																																																																																												$elm$json$Json$Decode$andThen,
																																																																																												function (x) {
																																																																																													return A2(
																																																																																														$elm$json$Json$Decode$map,
																																																																																														x,
																																																																																														A2($elm$json$Json$Decode$field, 'medium_low_nested_production', $elm$json$Json$Decode$float));
																																																																																												},
																																																																																												A2(
																																																																																													$elm$json$Json$Decode$andThen,
																																																																																													function (x) {
																																																																																														return A2(
																																																																																															$elm$json$Json$Decode$map,
																																																																																															x,
																																																																																															A2($elm$json$Json$Decode$field, 'medium_low_branch_doc', $elm$json$Json$Decode$float));
																																																																																													},
																																																																																													A2(
																																																																																														$elm$json$Json$Decode$andThen,
																																																																																														function (x) {
																																																																																															return A2(
																																																																																																$elm$json$Json$Decode$map,
																																																																																																x,
																																																																																																A2($elm$json$Json$Decode$field, 'medium_low_branch_comment', $elm$json$Json$Decode$float));
																																																																																														},
																																																																																														A2(
																																																																																															$elm$json$Json$Decode$andThen,
																																																																																															function (x) {
																																																																																																return A2(
																																																																																																	$elm$json$Json$Decode$map,
																																																																																																	x,
																																																																																																	A2($elm$json$Json$Decode$field, 'medium_low_branch_test', $elm$json$Json$Decode$float));
																																																																																															},
																																																																																															A2(
																																																																																																$elm$json$Json$Decode$andThen,
																																																																																																function (x) {
																																																																																																	return A2(
																																																																																																		$elm$json$Json$Decode$map,
																																																																																																		x,
																																																																																																		A2($elm$json$Json$Decode$field, 'medium_low_branch_production', $elm$json$Json$Decode$float));
																																																																																																},
																																																																																																A2(
																																																																																																	$elm$json$Json$Decode$andThen,
																																																																																																	function (x) {
																																																																																																		return A2(
																																																																																																			$elm$json$Json$Decode$map,
																																																																																																			x,
																																																																																																			A2($elm$json$Json$Decode$field, 'medium_low_plain_doc', $elm$json$Json$Decode$float));
																																																																																																	},
																																																																																																	A2(
																																																																																																		$elm$json$Json$Decode$andThen,
																																																																																																		function (x) {
																																																																																																			return A2(
																																																																																																				$elm$json$Json$Decode$map,
																																																																																																				x,
																																																																																																				A2($elm$json$Json$Decode$field, 'medium_low_plain_comment', $elm$json$Json$Decode$float));
																																																																																																		},
																																																																																																		A2(
																																																																																																			$elm$json$Json$Decode$andThen,
																																																																																																			function (x) {
																																																																																																				return A2(
																																																																																																					$elm$json$Json$Decode$map,
																																																																																																					x,
																																																																																																					A2($elm$json$Json$Decode$field, 'medium_low_plain_test', $elm$json$Json$Decode$float));
																																																																																																			},
																																																																																																			A2(
																																																																																																				$elm$json$Json$Decode$andThen,
																																																																																																				function (x) {
																																																																																																					return A2(
																																																																																																						$elm$json$Json$Decode$map,
																																																																																																						x,
																																																																																																						A2($elm$json$Json$Decode$field, 'medium_low_plain_production', $elm$json$Json$Decode$float));
																																																																																																				},
																																																																																																				A2(
																																																																																																					$elm$json$Json$Decode$andThen,
																																																																																																					function (x) {
																																																																																																						return A2(
																																																																																																							$elm$json$Json$Decode$map,
																																																																																																							x,
																																																																																																							A2($elm$json$Json$Decode$field, 'low_nested_doc', $elm$json$Json$Decode$float));
																																																																																																					},
																																																																																																					A2(
																																																																																																						$elm$json$Json$Decode$andThen,
																																																																																																						function (x) {
																																																																																																							return A2(
																																																																																																								$elm$json$Json$Decode$map,
																																																																																																								x,
																																																																																																								A2($elm$json$Json$Decode$field, 'low_nested_comment', $elm$json$Json$Decode$float));
																																																																																																						},
																																																																																																						A2(
																																																																																																							$elm$json$Json$Decode$andThen,
																																																																																																							function (x) {
																																																																																																								return A2(
																																																																																																									$elm$json$Json$Decode$map,
																																																																																																									x,
																																																																																																									A2($elm$json$Json$Decode$field, 'low_nested_test', $elm$json$Json$Decode$float));
																																																																																																							},
																																																																																																							A2(
																																																																																																								$elm$json$Json$Decode$andThen,
																																																																																																								function (x) {
																																																																																																									return A2(
																																																																																																										$elm$json$Json$Decode$map,
																																																																																																										x,
																																																																																																										A2($elm$json$Json$Decode$field, 'low_nested_production', $elm$json$Json$Decode$float));
																																																																																																								},
																																																																																																								A2(
																																																																																																									$elm$json$Json$Decode$andThen,
																																																																																																									function (x) {
																																																																																																										return A2(
																																																																																																											$elm$json$Json$Decode$map,
																																																																																																											x,
																																																																																																											A2($elm$json$Json$Decode$field, 'low_branch_doc', $elm$json$Json$Decode$float));
																																																																																																									},
																																																																																																									A2(
																																																																																																										$elm$json$Json$Decode$andThen,
																																																																																																										function (x) {
																																																																																																											return A2(
																																																																																																												$elm$json$Json$Decode$map,
																																																																																																												x,
																																																																																																												A2($elm$json$Json$Decode$field, 'low_branch_comment', $elm$json$Json$Decode$float));
																																																																																																										},
																																																																																																										A2(
																																																																																																											$elm$json$Json$Decode$andThen,
																																																																																																											function (x) {
																																																																																																												return A2(
																																																																																																													$elm$json$Json$Decode$map,
																																																																																																													x,
																																																																																																													A2($elm$json$Json$Decode$field, 'low_branch_test', $elm$json$Json$Decode$float));
																																																																																																											},
																																																																																																											A2(
																																																																																																												$elm$json$Json$Decode$andThen,
																																																																																																												function (x) {
																																																																																																													return A2(
																																																																																																														$elm$json$Json$Decode$map,
																																																																																																														x,
																																																																																																														A2($elm$json$Json$Decode$field, 'low_branch_production', $elm$json$Json$Decode$float));
																																																																																																												},
																																																																																																												A2(
																																																																																																													$elm$json$Json$Decode$andThen,
																																																																																																													function (x) {
																																																																																																														return A2(
																																																																																																															$elm$json$Json$Decode$map,
																																																																																																															x,
																																																																																																															A2($elm$json$Json$Decode$field, 'low_plain_doc', $elm$json$Json$Decode$float));
																																																																																																													},
																																																																																																													A2(
																																																																																																														$elm$json$Json$Decode$andThen,
																																																																																																														function (x) {
																																																																																																															return A2(
																																																																																																																$elm$json$Json$Decode$map,
																																																																																																																x,
																																																																																																																A2($elm$json$Json$Decode$field, 'low_plain_comment', $elm$json$Json$Decode$float));
																																																																																																														},
																																																																																																														A2(
																																																																																																															$elm$json$Json$Decode$andThen,
																																																																																																															function (x) {
																																																																																																																return A2(
																																																																																																																	$elm$json$Json$Decode$map,
																																																																																																																	x,
																																																																																																																	A2($elm$json$Json$Decode$field, 'low_plain_test', $elm$json$Json$Decode$float));
																																																																																																															},
																																																																																																															A2(
																																																																																																																$elm$json$Json$Decode$andThen,
																																																																																																																function (x) {
																																																																																																																	return A2(
																																																																																																																		$elm$json$Json$Decode$map,
																																																																																																																		x,
																																																																																																																		A2($elm$json$Json$Decode$field, 'low_plain_production', $elm$json$Json$Decode$float));
																																																																																																																},
																																																																																																																A2(
																																																																																																																	$elm$json$Json$Decode$andThen,
																																																																																																																	function (x) {
																																																																																																																		return A2(
																																																																																																																			$elm$json$Json$Decode$map,
																																																																																																																			x,
																																																																																																																			A2($elm$json$Json$Decode$field, 'formatting_nested_doc', $elm$json$Json$Decode$float));
																																																																																																																	},
																																																																																																																	A2(
																																																																																																																		$elm$json$Json$Decode$andThen,
																																																																																																																		function (x) {
																																																																																																																			return A2(
																																																																																																																				$elm$json$Json$Decode$map,
																																																																																																																				x,
																																																																																																																				A2($elm$json$Json$Decode$field, 'formatting_nested_comment', $elm$json$Json$Decode$float));
																																																																																																																		},
																																																																																																																		A2(
																																																																																																																			$elm$json$Json$Decode$andThen,
																																																																																																																			function (x) {
																																																																																																																				return A2(
																																																																																																																					$elm$json$Json$Decode$map,
																																																																																																																					x,
																																																																																																																					A2($elm$json$Json$Decode$field, 'formatting_nested_test', $elm$json$Json$Decode$float));
																																																																																																																			},
																																																																																																																			A2(
																																																																																																																				$elm$json$Json$Decode$andThen,
																																																																																																																				function (x) {
																																																																																																																					return A2(
																																																																																																																						$elm$json$Json$Decode$map,
																																																																																																																						x,
																																																																																																																						A2($elm$json$Json$Decode$field, 'formatting_nested_production', $elm$json$Json$Decode$float));
																																																																																																																				},
																																																																																																																				A2(
																																																																																																																					$elm$json$Json$Decode$andThen,
																																																																																																																					function (x) {
																																																																																																																						return A2(
																																																																																																																							$elm$json$Json$Decode$map,
																																																																																																																							x,
																																																																																																																							A2($elm$json$Json$Decode$field, 'formatting_branch_doc', $elm$json$Json$Decode$float));
																																																																																																																					},
																																																																																																																					A2(
																																																																																																																						$elm$json$Json$Decode$andThen,
																																																																																																																						function (x) {
																																																																																																																							return A2(
																																																																																																																								$elm$json$Json$Decode$map,
																																																																																																																								x,
																																																																																																																								A2($elm$json$Json$Decode$field, 'formatting_branch_comment', $elm$json$Json$Decode$float));
																																																																																																																						},
																																																																																																																						A2(
																																																																																																																							$elm$json$Json$Decode$andThen,
																																																																																																																							function (x) {
																																																																																																																								return A2(
																																																																																																																									$elm$json$Json$Decode$map,
																																																																																																																									x,
																																																																																																																									A2($elm$json$Json$Decode$field, 'formatting_branch_test', $elm$json$Json$Decode$float));
																																																																																																																							},
																																																																																																																							A2(
																																																																																																																								$elm$json$Json$Decode$andThen,
																																																																																																																								function (x) {
																																																																																																																									return A2(
																																																																																																																										$elm$json$Json$Decode$map,
																																																																																																																										x,
																																																																																																																										A2($elm$json$Json$Decode$field, 'formatting_branch_production', $elm$json$Json$Decode$float));
																																																																																																																								},
																																																																																																																								A2(
																																																																																																																									$elm$json$Json$Decode$andThen,
																																																																																																																									function (x) {
																																																																																																																										return A2(
																																																																																																																											$elm$json$Json$Decode$map,
																																																																																																																											x,
																																																																																																																											A2($elm$json$Json$Decode$field, 'formatting_plain_doc', $elm$json$Json$Decode$float));
																																																																																																																									},
																																																																																																																									A2(
																																																																																																																										$elm$json$Json$Decode$andThen,
																																																																																																																										function (x) {
																																																																																																																											return A2(
																																																																																																																												$elm$json$Json$Decode$map,
																																																																																																																												x,
																																																																																																																												A2($elm$json$Json$Decode$field, 'formatting_plain_comment', $elm$json$Json$Decode$float));
																																																																																																																										},
																																																																																																																										A2(
																																																																																																																											$elm$json$Json$Decode$andThen,
																																																																																																																											function (x) {
																																																																																																																												return A2(
																																																																																																																													$elm$json$Json$Decode$map,
																																																																																																																													x,
																																																																																																																													A2($elm$json$Json$Decode$field, 'formatting_plain_test', $elm$json$Json$Decode$float));
																																																																																																																											},
																																																																																																																											A2(
																																																																																																																												$elm$json$Json$Decode$andThen,
																																																																																																																												function (x) {
																																																																																																																													return A2(
																																																																																																																														$elm$json$Json$Decode$map,
																																																																																																																														x,
																																																																																																																														A2($elm$json$Json$Decode$field, 'formatting_plain_production', $elm$json$Json$Decode$float));
																																																																																																																												},
																																																																																																																												A2(
																																																																																																																													$elm$json$Json$Decode$andThen,
																																																																																																																													function (x) {
																																																																																																																														return A2(
																																																																																																																															$elm$json$Json$Decode$map,
																																																																																																																															x,
																																																																																																																															A2($elm$json$Json$Decode$field, 'new_doc', $elm$json$Json$Decode$float));
																																																																																																																													},
																																																																																																																													A2(
																																																																																																																														$elm$json$Json$Decode$andThen,
																																																																																																																														function (x) {
																																																																																																																															return A2(
																																																																																																																																$elm$json$Json$Decode$map,
																																																																																																																																x,
																																																																																																																																A2($elm$json$Json$Decode$field, 'new_comment', $elm$json$Json$Decode$float));
																																																																																																																														},
																																																																																																																														A2(
																																																																																																																															$elm$json$Json$Decode$andThen,
																																																																																																																															function (x) {
																																																																																																																																return A2(
																																																																																																																																	$elm$json$Json$Decode$map,
																																																																																																																																	x,
																																																																																																																																	A2($elm$json$Json$Decode$field, 'new_test', $elm$json$Json$Decode$float));
																																																																																																																															},
																																																																																																																															A2(
																																																																																																																																$elm$json$Json$Decode$andThen,
																																																																																																																																function (x) {
																																																																																																																																	return A2(
																																																																																																																																		$elm$json$Json$Decode$map,
																																																																																																																																		x,
																																																																																																																																		A2($elm$json$Json$Decode$field, 'new_production', $elm$json$Json$Decode$float));
																																																																																																																																},
																																																																																																																																A2(
																																																																																																																																	$elm$json$Json$Decode$andThen,
																																																																																																																																	function (x) {
																																																																																																																																		return A2(
																																																																																																																																			$elm$json$Json$Decode$map,
																																																																																																																																			x,
																																																																																																																																			A2($elm$json$Json$Decode$field, 'copy_doc', $elm$json$Json$Decode$float));
																																																																																																																																	},
																																																																																																																																	A2(
																																																																																																																																		$elm$json$Json$Decode$andThen,
																																																																																																																																		function (x) {
																																																																																																																																			return A2(
																																																																																																																																				$elm$json$Json$Decode$map,
																																																																																																																																				x,
																																																																																																																																				A2($elm$json$Json$Decode$field, 'copy_comment', $elm$json$Json$Decode$float));
																																																																																																																																		},
																																																																																																																																		A2(
																																																																																																																																			$elm$json$Json$Decode$andThen,
																																																																																																																																			function (x) {
																																																																																																																																				return A2(
																																																																																																																																					$elm$json$Json$Decode$map,
																																																																																																																																					x,
																																																																																																																																					A2($elm$json$Json$Decode$field, 'copy_test', $elm$json$Json$Decode$float));
																																																																																																																																			},
																																																																																																																																			A2(
																																																																																																																																				$elm$json$Json$Decode$andThen,
																																																																																																																																				function (x) {
																																																																																																																																					return A2(
																																																																																																																																						$elm$json$Json$Decode$map,
																																																																																																																																						x,
																																																																																																																																						A2($elm$json$Json$Decode$field, 'copy_production', $elm$json$Json$Decode$float));
																																																																																																																																				},
																																																																																																																																				A2(
																																																																																																																																					$elm$json$Json$Decode$andThen,
																																																																																																																																					function (x) {
																																																																																																																																						return A2(
																																																																																																																																							$elm$json$Json$Decode$map,
																																																																																																																																							x,
																																																																																																																																							A2($elm$json$Json$Decode$field, 'move_doc', $elm$json$Json$Decode$float));
																																																																																																																																					},
																																																																																																																																					A2(
																																																																																																																																						$elm$json$Json$Decode$andThen,
																																																																																																																																						function (x) {
																																																																																																																																							return A2(
																																																																																																																																								$elm$json$Json$Decode$map,
																																																																																																																																								x,
																																																																																																																																								A2($elm$json$Json$Decode$field, 'move_comment', $elm$json$Json$Decode$float));
																																																																																																																																						},
																																																																																																																																						A2(
																																																																																																																																							$elm$json$Json$Decode$andThen,
																																																																																																																																							function (x) {
																																																																																																																																								return A2(
																																																																																																																																									$elm$json$Json$Decode$map,
																																																																																																																																									x,
																																																																																																																																									A2($elm$json$Json$Decode$field, 'move_test', $elm$json$Json$Decode$float));
																																																																																																																																							},
																																																																																																																																							A2(
																																																																																																																																								$elm$json$Json$Decode$andThen,
																																																																																																																																								function (x) {
																																																																																																																																									return A2(
																																																																																																																																										$elm$json$Json$Decode$map,
																																																																																																																																										x,
																																																																																																																																										A2($elm$json$Json$Decode$field, 'move_production', $elm$json$Json$Decode$float));
																																																																																																																																								},
																																																																																																																																								A2(
																																																																																																																																									$elm$json$Json$Decode$andThen,
																																																																																																																																									function (x) {
																																																																																																																																										return A2(
																																																																																																																																											$elm$json$Json$Decode$map,
																																																																																																																																											x,
																																																																																																																																											A2($elm$json$Json$Decode$field, 'high_doc', $elm$json$Json$Decode$float));
																																																																																																																																									},
																																																																																																																																									A2(
																																																																																																																																										$elm$json$Json$Decode$andThen,
																																																																																																																																										function (x) {
																																																																																																																																											return A2(
																																																																																																																																												$elm$json$Json$Decode$map,
																																																																																																																																												x,
																																																																																																																																												A2($elm$json$Json$Decode$field, 'high_comment', $elm$json$Json$Decode$float));
																																																																																																																																										},
																																																																																																																																										A2(
																																																																																																																																											$elm$json$Json$Decode$andThen,
																																																																																																																																											function (x) {
																																																																																																																																												return A2(
																																																																																																																																													$elm$json$Json$Decode$map,
																																																																																																																																													x,
																																																																																																																																													A2($elm$json$Json$Decode$field, 'high_test', $elm$json$Json$Decode$float));
																																																																																																																																											},
																																																																																																																																											A2(
																																																																																																																																												$elm$json$Json$Decode$andThen,
																																																																																																																																												function (x) {
																																																																																																																																													return A2(
																																																																																																																																														$elm$json$Json$Decode$map,
																																																																																																																																														x,
																																																																																																																																														A2($elm$json$Json$Decode$field, 'high_production', $elm$json$Json$Decode$float));
																																																																																																																																												},
																																																																																																																																												A2(
																																																																																																																																													$elm$json$Json$Decode$andThen,
																																																																																																																																													function (x) {
																																																																																																																																														return A2(
																																																																																																																																															$elm$json$Json$Decode$map,
																																																																																																																																															x,
																																																																																																																																															A2($elm$json$Json$Decode$field, 'medium_high_doc', $elm$json$Json$Decode$float));
																																																																																																																																													},
																																																																																																																																													A2(
																																																																																																																																														$elm$json$Json$Decode$andThen,
																																																																																																																																														function (x) {
																																																																																																																																															return A2(
																																																																																																																																																$elm$json$Json$Decode$map,
																																																																																																																																																x,
																																																																																																																																																A2($elm$json$Json$Decode$field, 'medium_high_comment', $elm$json$Json$Decode$float));
																																																																																																																																														},
																																																																																																																																														A2(
																																																																																																																																															$elm$json$Json$Decode$andThen,
																																																																																																																																															function (x) {
																																																																																																																																																return A2(
																																																																																																																																																	$elm$json$Json$Decode$map,
																																																																																																																																																	x,
																																																																																																																																																	A2($elm$json$Json$Decode$field, 'medium_high_test', $elm$json$Json$Decode$float));
																																																																																																																																															},
																																																																																																																																															A2(
																																																																																																																																																$elm$json$Json$Decode$andThen,
																																																																																																																																																function (x) {
																																																																																																																																																	return A2(
																																																																																																																																																		$elm$json$Json$Decode$map,
																																																																																																																																																		x,
																																																																																																																																																		A2($elm$json$Json$Decode$field, 'medium_high_production', $elm$json$Json$Decode$float));
																																																																																																																																																},
																																																																																																																																																A2(
																																																																																																																																																	$elm$json$Json$Decode$andThen,
																																																																																																																																																	function (x) {
																																																																																																																																																		return A2(
																																																																																																																																																			$elm$json$Json$Decode$map,
																																																																																																																																																			x,
																																																																																																																																																			A2($elm$json$Json$Decode$field, 'medium_low_doc', $elm$json$Json$Decode$float));
																																																																																																																																																	},
																																																																																																																																																	A2(
																																																																																																																																																		$elm$json$Json$Decode$andThen,
																																																																																																																																																		function (x) {
																																																																																																																																																			return A2(
																																																																																																																																																				$elm$json$Json$Decode$map,
																																																																																																																																																				x,
																																																																																																																																																				A2($elm$json$Json$Decode$field, 'medium_low_comment', $elm$json$Json$Decode$float));
																																																																																																																																																		},
																																																																																																																																																		A2(
																																																																																																																																																			$elm$json$Json$Decode$andThen,
																																																																																																																																																			function (x) {
																																																																																																																																																				return A2(
																																																																																																																																																					$elm$json$Json$Decode$map,
																																																																																																																																																					x,
																																																																																																																																																					A2($elm$json$Json$Decode$field, 'medium_low_test', $elm$json$Json$Decode$float));
																																																																																																																																																			},
																																																																																																																																																			A2(
																																																																																																																																																				$elm$json$Json$Decode$andThen,
																																																																																																																																																				function (x) {
																																																																																																																																																					return A2(
																																																																																																																																																						$elm$json$Json$Decode$map,
																																																																																																																																																						x,
																																																																																																																																																						A2($elm$json$Json$Decode$field, 'medium_low_production', $elm$json$Json$Decode$float));
																																																																																																																																																				},
																																																																																																																																																				A2(
																																																																																																																																																					$elm$json$Json$Decode$andThen,
																																																																																																																																																					function (x) {
																																																																																																																																																						return A2(
																																																																																																																																																							$elm$json$Json$Decode$map,
																																																																																																																																																							x,
																																																																																																																																																							A2($elm$json$Json$Decode$field, 'low_doc', $elm$json$Json$Decode$float));
																																																																																																																																																					},
																																																																																																																																																					A2(
																																																																																																																																																						$elm$json$Json$Decode$andThen,
																																																																																																																																																						function (x) {
																																																																																																																																																							return A2(
																																																																																																																																																								$elm$json$Json$Decode$map,
																																																																																																																																																								x,
																																																																																																																																																								A2($elm$json$Json$Decode$field, 'low_comment', $elm$json$Json$Decode$float));
																																																																																																																																																						},
																																																																																																																																																						A2(
																																																																																																																																																							$elm$json$Json$Decode$andThen,
																																																																																																																																																							function (x) {
																																																																																																																																																								return A2(
																																																																																																																																																									$elm$json$Json$Decode$map,
																																																																																																																																																									x,
																																																																																																																																																									A2($elm$json$Json$Decode$field, 'low_test', $elm$json$Json$Decode$float));
																																																																																																																																																							},
																																																																																																																																																							A2(
																																																																																																																																																								$elm$json$Json$Decode$andThen,
																																																																																																																																																								function (x) {
																																																																																																																																																									return A2(
																																																																																																																																																										$elm$json$Json$Decode$map,
																																																																																																																																																										x,
																																																																																																																																																										A2($elm$json$Json$Decode$field, 'low_production', $elm$json$Json$Decode$float));
																																																																																																																																																								},
																																																																																																																																																								A2(
																																																																																																																																																									$elm$json$Json$Decode$andThen,
																																																																																																																																																									function (x) {
																																																																																																																																																										return A2(
																																																																																																																																																											$elm$json$Json$Decode$map,
																																																																																																																																																											x,
																																																																																																																																																											A2($elm$json$Json$Decode$field, 'formatting_doc', $elm$json$Json$Decode$float));
																																																																																																																																																									},
																																																																																																																																																									A2(
																																																																																																																																																										$elm$json$Json$Decode$andThen,
																																																																																																																																																										function (x) {
																																																																																																																																																											return A2(
																																																																																																																																																												$elm$json$Json$Decode$map,
																																																																																																																																																												x,
																																																																																																																																																												A2($elm$json$Json$Decode$field, 'formatting_comment', $elm$json$Json$Decode$float));
																																																																																																																																																										},
																																																																																																																																																										A2(
																																																																																																																																																											$elm$json$Json$Decode$andThen,
																																																																																																																																																											function (x) {
																																																																																																																																																												return A2(
																																																																																																																																																													$elm$json$Json$Decode$map,
																																																																																																																																																													x,
																																																																																																																																																													A2($elm$json$Json$Decode$field, 'formatting_test', $elm$json$Json$Decode$float));
																																																																																																																																																											},
																																																																																																																																																											A2(
																																																																																																																																																												$elm$json$Json$Decode$andThen,
																																																																																																																																																												function (x) {
																																																																																																																																																													return A2(
																																																																																																																																																														$elm$json$Json$Decode$map,
																																																																																																																																																														x,
																																																																																																																																																														A2($elm$json$Json$Decode$field, 'formatting_production', $elm$json$Json$Decode$float));
																																																																																																																																																												},
																																																																																																																																																												A2(
																																																																																																																																																													$elm$json$Json$Decode$andThen,
																																																																																																																																																													function (x) {
																																																																																																																																																														return A2(
																																																																																																																																																															$elm$json$Json$Decode$map,
																																																																																																																																																															x,
																																																																																																																																																															A2($elm$json$Json$Decode$field, 'traceability_relocated_count', $elm$json$Json$Decode$float));
																																																																																																																																																													},
																																																																																																																																																													A2(
																																																																																																																																																														$elm$json$Json$Decode$andThen,
																																																																																																																																																														function (x) {
																																																																																																																																																															return A2(
																																																																																																																																																																$elm$json$Json$Decode$map,
																																																																																																																																																																x,
																																																																																																																																																																A2($elm$json$Json$Decode$field, 'traceability_added_removed_count', $elm$json$Json$Decode$float));
																																																																																																																																																														},
																																																																																																																																																														A2(
																																																																																																																																																															$elm$json$Json$Decode$andThen,
																																																																																																																																																															function (x) {
																																																																																																																																																																return A2(
																																																																																																																																																																	$elm$json$Json$Decode$map,
																																																																																																																																																																	x,
																																																																																																																																																																	A2($elm$json$Json$Decode$field, 'traceability_points', $elm$json$Json$Decode$float));
																																																																																																																																																															},
																																																																																																																																																															A2(
																																																																																																																																																																$elm$json$Json$Decode$andThen,
																																																																																																																																																																function (x) {
																																																																																																																																																																	return A2(
																																																																																																																																																																		$elm$json$Json$Decode$map,
																																																																																																																																																																		x,
																																																																																																																																																																		A2($elm$json$Json$Decode$field, 'doc_points', $elm$json$Json$Decode$float));
																																																																																																																																																																},
																																																																																																																																																																A2(
																																																																																																																																																																	$elm$json$Json$Decode$andThen,
																																																																																																																																																																	function (x) {
																																																																																																																																																																		return A2(
																																																																																																																																																																			$elm$json$Json$Decode$map,
																																																																																																																																																																			x,
																																																																																																																																																																			A2($elm$json$Json$Decode$field, 'comment_points', $elm$json$Json$Decode$float));
																																																																																																																																																																	},
																																																																																																																																																																	A2(
																																																																																																																																																																		$elm$json$Json$Decode$andThen,
																																																																																																																																																																		function (x) {
																																																																																																																																																																			return A2(
																																																																																																																																																																				$elm$json$Json$Decode$map,
																																																																																																																																																																				x,
																																																																																																																																																																				A2($elm$json$Json$Decode$field, 'test_points', $elm$json$Json$Decode$float));
																																																																																																																																																																		},
																																																																																																																																																																		A2(
																																																																																																																																																																			$elm$json$Json$Decode$andThen,
																																																																																																																																																																			function (x) {
																																																																																																																																																																				return A2(
																																																																																																																																																																					$elm$json$Json$Decode$map,
																																																																																																																																																																					x,
																																																																																																																																																																					A2($elm$json$Json$Decode$field, 'production_points', $elm$json$Json$Decode$float));
																																																																																																																																																																			},
																																																																																																																																																																			A2(
																																																																																																																																																																				$elm$json$Json$Decode$andThen,
																																																																																																																																																																				function (x) {
																																																																																																																																																																					return A2(
																																																																																																																																																																						$elm$json$Json$Decode$map,
																																																																																																																																																																						x,
																																																																																																																																																																						A2($elm$json$Json$Decode$field, 'new_points', $elm$json$Json$Decode$float));
																																																																																																																																																																				},
																																																																																																																																																																				A2(
																																																																																																																																																																					$elm$json$Json$Decode$andThen,
																																																																																																																																																																					function (x) {
																																																																																																																																																																						return A2(
																																																																																																																																																																							$elm$json$Json$Decode$map,
																																																																																																																																																																							x,
																																																																																																																																																																							A2($elm$json$Json$Decode$field, 'copy_points', $elm$json$Json$Decode$float));
																																																																																																																																																																					},
																																																																																																																																																																					A2(
																																																																																																																																																																						$elm$json$Json$Decode$andThen,
																																																																																																																																																																						function (x) {
																																																																																																																																																																							return A2(
																																																																																																																																																																								$elm$json$Json$Decode$map,
																																																																																																																																																																								x,
																																																																																																																																																																								A2($elm$json$Json$Decode$field, 'move_points', $elm$json$Json$Decode$float));
																																																																																																																																																																						},
																																																																																																																																																																						A2(
																																																																																																																																																																							$elm$json$Json$Decode$andThen,
																																																																																																																																																																							function (x) {
																																																																																																																																																																								return A2(
																																																																																																																																																																									$elm$json$Json$Decode$map,
																																																																																																																																																																									x,
																																																																																																																																																																									A2($elm$json$Json$Decode$field, 'high_points', $elm$json$Json$Decode$float));
																																																																																																																																																																							},
																																																																																																																																																																							A2(
																																																																																																																																																																								$elm$json$Json$Decode$andThen,
																																																																																																																																																																								function (x) {
																																																																																																																																																																									return A2(
																																																																																																																																																																										$elm$json$Json$Decode$map,
																																																																																																																																																																										x,
																																																																																																																																																																										A2($elm$json$Json$Decode$field, 'medium_high_points', $elm$json$Json$Decode$float));
																																																																																																																																																																								},
																																																																																																																																																																								A2(
																																																																																																																																																																									$elm$json$Json$Decode$andThen,
																																																																																																																																																																									function (x) {
																																																																																																																																																																										return A2(
																																																																																																																																																																											$elm$json$Json$Decode$map,
																																																																																																																																																																											x,
																																																																																																																																																																											A2($elm$json$Json$Decode$field, 'medium_low_points', $elm$json$Json$Decode$float));
																																																																																																																																																																									},
																																																																																																																																																																									A2(
																																																																																																																																																																										$elm$json$Json$Decode$andThen,
																																																																																																																																																																										function (x) {
																																																																																																																																																																											return A2(
																																																																																																																																																																												$elm$json$Json$Decode$map,
																																																																																																																																																																												x,
																																																																																																																																																																												A2($elm$json$Json$Decode$field, 'low_points', $elm$json$Json$Decode$float));
																																																																																																																																																																										},
																																																																																																																																																																										A2(
																																																																																																																																																																											$elm$json$Json$Decode$andThen,
																																																																																																																																																																											function (x) {
																																																																																																																																																																												return A2(
																																																																																																																																																																													$elm$json$Json$Decode$map,
																																																																																																																																																																													x,
																																																																																																																																																																													A2($elm$json$Json$Decode$field, 'formatting_points', $elm$json$Json$Decode$float));
																																																																																																																																																																											},
																																																																																																																																																																											A2(
																																																																																																																																																																												$elm$json$Json$Decode$andThen,
																																																																																																																																																																												function (x) {
																																																																																																																																																																													return A2(
																																																																																																																																																																														$elm$json$Json$Decode$map,
																																																																																																																																																																														x,
																																																																																																																																																																														A2($elm$json$Json$Decode$field, 'removed_points', $elm$json$Json$Decode$float));
																																																																																																																																																																												},
																																																																																																																																																																												A2(
																																																																																																																																																																													$elm$json$Json$Decode$andThen,
																																																																																																																																																																													function (x) {
																																																																																																																																																																														return A2(
																																																																																																																																																																															$elm$json$Json$Decode$map,
																																																																																																																																																																															x,
																																																																																																																																																																															A2($elm$json$Json$Decode$field, 'added_points', $elm$json$Json$Decode$float));
																																																																																																																																																																													},
																																																																																																																																																																													$elm$json$Json$Decode$succeed($author$project$Generated$Types$WeightedLocBreakdown))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));
var $author$project$Generated$Types$weightedLocInfoDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2(
				$elm$json$Json$Decode$field,
				'breakdown',
				$elm$json$Json$Decode$nullable($author$project$Generated$Types$weightedLocBreakdownDecoder)));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2(
					$elm$json$Json$Decode$field,
					'points_removed',
					$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2(
						$elm$json$Json$Decode$field,
						'points_added',
						$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'status', $elm$json$Json$Decode$string));
				},
				$elm$json$Json$Decode$succeed($author$project$Generated$Types$WeightedLocInfo)))));
var $author$project$Generated$Types$rowDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2(
				$elm$json$Json$Decode$field,
				'weighted_loc',
				$elm$json$Json$Decode$nullable($author$project$Generated$Types$weightedLocInfoDecoder)));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2(
					$elm$json$Json$Decode$field,
					'churn',
					$elm$json$Json$Decode$nullable($author$project$Generated$Types$churnInfoDecoder)));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2(
						$elm$json$Json$Decode$field,
						'loc_velocity',
						$elm$json$Json$Decode$nullable($author$project$Generated$Types$locVelocityInfoDecoder)));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2(
							$elm$json$Json$Decode$field,
							'monthly_trend',
							$elm$json$Json$Decode$nullable($author$project$Generated$Types$monthlyTrendInfoDecoder)));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2(
								$elm$json$Json$Decode$field,
								'module',
								$elm$json$Json$Decode$nullable($author$project$Generated$Types$moduleInfoDecoder)));
					},
					A2(
						$elm$json$Json$Decode$andThen,
						function (x) {
							return A2(
								$elm$json$Json$Decode$map,
								x,
								A2(
									$elm$json$Json$Decode$field,
									'file',
									$elm$json$Json$Decode$nullable($author$project$Generated$Types$fileInfoDecoder)));
						},
						A2(
							$elm$json$Json$Decode$andThen,
							function (x) {
								return A2(
									$elm$json$Json$Decode$map,
									x,
									A2(
										$elm$json$Json$Decode$field,
										'summary',
										$elm$json$Json$Decode$nullable($author$project$Generated$Types$summaryTotalsDecoder)));
							},
							A2(
								$elm$json$Json$Decode$andThen,
								function (x) {
									return A2(
										$elm$json$Json$Decode$map,
										x,
										A2($elm$json$Json$Decode$field, 'counts', $author$project$Generated$Types$rowLineCountsDecoder));
								},
								A2(
									$elm$json$Json$Decode$andThen,
									function (x) {
										return A2(
											$elm$json$Json$Decode$map,
											x,
											A2($elm$json$Json$Decode$field, 'identity', $author$project$Generated$Types$prIdentityDecoder));
									},
									$elm$json$Json$Decode$succeed($author$project$Generated$Types$Row))))))))));
var $author$project$Modern$PageData$decoder = A7(
	$elm$json$Json$Decode$map6,
	$author$project$Modern$PageData$PageData,
	A2(
		$elm$json$Json$Decode$field,
		'rows',
		A2(
			$elm$json$Json$Decode$map,
			$author$project$Modern$Data$fromRows,
			$elm$json$Json$Decode$list($author$project$Generated$Types$rowDecoder))),
	A2($elm$json$Json$Decode$field, 'weights', $author$project$Generated$Types$effortWeightsDecoder),
	A3($author$project$Modern$PageData$optionalField, 'legends', $author$project$Legend$decoder, $author$project$Modern$PageData$emptyLegends),
	A3($author$project$Modern$PageData$optionalField, 'notices', $author$project$Notices$decoder, $author$project$Modern$PageData$emptyNotices),
	A3(
		$author$project$Modern$PageData$optionalField,
		'file_evidence',
		A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, $author$project$Modern$FileEvidence$decoder),
		$elm$core$Maybe$Nothing),
	A3($author$project$Modern$PageData$optionalField, 'file_evidence', $author$project$Modern$SourceReview$decoder, $elm$core$Dict$empty));
var $elm$core$Result$mapError = F2(
	function (f, result) {
		if (!result.$) {
			var v = result.a;
			return $elm$core$Result$Ok(v);
		} else {
			var e = result.a;
			return $elm$core$Result$Err(
				f(e));
		}
	});
var $author$project$Modern$PageData$decode = function (text) {
	return A2(
		$elm$core$Result$mapError,
		$elm$json$Json$Decode$errorToString,
		A2($elm$json$Json$Decode$decodeString, $author$project$Modern$PageData$decoder, text));
};
var $elm$json$Json$Decode$map4 = _Json_map4;
var $elm$core$Result$toMaybe = function (result) {
	if (!result.$) {
		var v = result.a;
		return $elm$core$Maybe$Just(v);
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $author$project$Modern$Scoring$decodeSaved = F2(
	function (reportBuckets, text) {
		var withReportThresholds = function (saved) {
			return _Utils_update(
				saved,
				{kt: reportBuckets.kt, eJ: reportBuckets.eJ, ku: reportBuckets.ku});
		};
		var decoder = A2(
			$elm$json$Json$Decode$andThen,
			function (v) {
				return (v === 1) ? A5(
					$elm$json$Json$Decode$map4,
					F4(
						function (buckets, trace, complexity, content) {
							return {
								dD: A2($elm$core$Maybe$map, withReportThresholds, buckets),
								dE: complexity,
								dF: content,
								hw: $elm$core$Maybe$Nothing,
								hx: $elm$core$Maybe$Nothing,
								dG: trace
							};
						}),
					A2(
						$elm$json$Json$Decode$field,
						'buckets',
						$elm$json$Json$Decode$nullable($author$project$Generated$Types$bucketWeightsDecoder)),
					A2(
						$elm$json$Json$Decode$field,
						'traceability_weight',
						$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
					A2(
						$elm$json$Json$Decode$field,
						'complexity',
						$elm$json$Json$Decode$nullable($author$project$Generated$Types$complexityWeightsDecoder)),
					A2(
						$elm$json$Json$Decode$field,
						'content',
						$elm$json$Json$Decode$nullable($author$project$Generated$Types$contentFactorsDecoder))) : $elm$json$Json$Decode$fail('unsupported saved-weights version');
			},
			A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$int));
		return $elm$core$Result$toMaybe(
			A2($elm$json$Json$Decode$decodeString, decoder, text));
	});
var $author$project$WeightsPanel$init = {dD: $elm$core$Maybe$Nothing, dE: $elm$core$Maybe$Nothing, dF: $elm$core$Maybe$Nothing, hw: $elm$core$Maybe$Nothing, hx: $elm$core$Maybe$Nothing, dG: $elm$core$Maybe$Nothing};
var $author$project$Modern$Theme$Dark = 1;
var $author$project$Modern$Theme$Light = 0;
var $author$project$Modern$Theme$fromString = function (s) {
	switch (s) {
		case 'light':
			return $elm$core$Maybe$Just(0);
		case 'dark':
			return $elm$core$Maybe$Just(1);
		default:
			return $elm$core$Maybe$Nothing;
	}
};
var $author$project$Modern$Theme$initial = F2(
	function (saved, systemDark) {
		var _v0 = A2($elm$core$Maybe$andThen, $author$project$Modern$Theme$fromString, saved);
		if (!_v0.$) {
			var theme = _v0.a;
			return theme;
		} else {
			return systemDark ? 1 : 0;
		}
	});
var $elm$core$Result$map = F2(
	function (func, ra) {
		if (!ra.$) {
			var a = ra.a;
			return $elm$core$Result$Ok(
				func(a));
		} else {
			var e = ra.a;
			return $elm$core$Result$Err(e);
		}
	});
var $elm$core$Platform$Cmd$batch = _Platform_batch;
var $elm$core$Platform$Cmd$none = $elm$core$Platform$Cmd$batch(_List_Nil);
var $author$project$Modern$Data$AddedPoints = F3(
	function (production, test, other) {
		return {d0: other, jQ: production, kp: test};
	});
var $author$project$WeightsPanel$effectiveBuckets = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.dD);
	});
var $author$project$WeightsPanel$effectiveContentFactors = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.dF);
	});
var $author$project$WeightsPanel$effectiveTraceabilityWeight = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.dG);
	});
var $author$project$WeightsPanel$effectiveComplexity = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.dE);
	});
var $elm$core$Basics$neq = _Utils_notEqual;
var $author$project$Modern$Scoring$isCustom = F2(
	function (weights, panel) {
		var bucketValues = function (x) {
			return _List_fromArray(
				[x.fq, x.fs, x.fu, x.ft, x.fr, x.fv, x.cH, x.fw]);
		};
		var b = A2($author$project$WeightsPanel$effectiveBuckets, weights.fx, panel);
		return (!_Utils_eq(
			bucketValues(b),
			bucketValues(weights.fx))) || ((!_Utils_eq(
			A2($author$project$WeightsPanel$effectiveTraceabilityWeight, weights.kK.kO, panel),
			weights.kK.kO)) || ((!_Utils_eq(
			A2($author$project$WeightsPanel$effectiveComplexity, weights.cN, panel),
			weights.cN)) || (!_Utils_eq(
			A2($author$project$WeightsPanel$effectiveContentFactors, weights.bH, panel),
			weights.bH))));
	});
var $author$project$WeightsPanel$liveComplexity = function (state) {
	return state.dE;
};
var $elm$core$Basics$min = F2(
	function (x, y) {
		return (_Utils_cmp(x, y) < 0) ? x : y;
	});
var $author$project$Score$applyShapeComplexity = F2(
	function (w, g) {
		var plainMult = A2($elm$core$Basics$min, w.fM, w.fK);
		var nestedMult = A2($elm$core$Basics$min, w.fL, w.fK);
		var branchMult = A2($elm$core$Basics$min, w.fJ, w.fK);
		var combine = F3(
			function (plain, branch, nested) {
				return ((plain * plainMult) + (branch * branchMult)) + (nested * nestedMult);
			});
		return {
			fU: A3(combine, g.f1, g.fQ, g.fW),
			fV: A3(combine, g.f2, g.fR, g.fX),
			f6: A3(combine, g.f3, g.fS, g.fY),
			f7: A3(combine, g.f4, g.fT, g.fZ),
			gD: A3(combine, g.gM, g.gz, g.gF),
			gE: A3(combine, g.gN, g.gA, g.gG),
			gR: A3(combine, g.gO, g.gB, g.gH),
			gS: A3(combine, g.gP, g.gC, g.gI),
			gZ: A3(combine, g.g6, g.gV, g.g$),
			g_: A3(combine, g.g7, g.gW, g.g0),
			hb: A3(combine, g.g8, g.gX, g.g1),
			hc: A3(combine, g.g9, g.gY, g.g2),
			hE: A3(combine, g.hN, g.hA, g.hG),
			hF: A3(combine, g.hO, g.hB, g.hH),
			hS: A3(combine, g.hP, g.hC, g.hI),
			hT: A3(combine, g.hQ, g.hD, g.hJ),
			h_: A3(combine, g.h7, g.hW, g.h0),
			h$: A3(combine, g.h8, g.hX, g.h1),
			ic: A3(combine, g.h9, g.hY, g.h2),
			id: A3(combine, g.ia, g.hZ, g.h3),
			ii: A3(combine, g.ir, g.ie, g.ik),
			ij: A3(combine, g.is, g.$8, g.il),
			iw: A3(combine, g.it, g.ig, g.im),
			ix: A3(combine, g.iu, g.ih, g.$9),
			iL: A3(combine, g.iU, g.iH, g.iN),
			iM: A3(combine, g.iV, g.iI, g.iO),
			iZ: A3(combine, g.iW, g.iJ, g.iP),
			i_: A3(combine, g.iX, g.iK, g.iQ),
			jb: A3(combine, g.jk, g.i7, g.jd),
			jc: A3(combine, g.jl, g.i8, g.je),
			jp: A3(combine, g.jm, g.i9, g.jf),
			jq: A3(combine, g.jn, g.ja, g.jg)
		};
	});
var $author$project$Score$breakdownPoints = F2(
	function (b, grid) {
		var testPoints = (((((((grid.gS * b.fq) + (grid.hT * b.fs)) + (grid.ix * b.fu)) + (grid.id * b.ft)) + (grid.hc * b.fr)) + (grid.i_ * b.fv)) + (grid.f7 * b.cH)) + (grid.jq * b.fw);
		var productionPoints = (((((((grid.gR * b.fq) + (grid.hS * b.fs)) + (grid.iw * b.fu)) + (grid.ic * b.ft)) + (grid.hb * b.fr)) + (grid.iZ * b.fv)) + (grid.f6 * b.cH)) + (grid.jp * b.fw);
		var newPoints = (((grid.jp + grid.jq) + grid.jb) + grid.jc) * b.fw;
		var movePoints = (((grid.iZ + grid.i_) + grid.iL) + grid.iM) * b.fv;
		var mediumLowPoints = (((grid.iw + grid.ix) + grid.ii) + grid.ij) * b.fu;
		var mediumHighPoints = (((grid.ic + grid.id) + grid.h_) + grid.h$) * b.ft;
		var lowPoints = (((grid.hS + grid.hT) + grid.hE) + grid.hF) * b.fs;
		var highPoints = (((grid.hb + grid.hc) + grid.gZ) + grid.g_) * b.fr;
		var formattingPoints = (((grid.gR + grid.gS) + grid.gD) + grid.gE) * b.fq;
		var docPoints = (((((((grid.gE * b.fq) + (grid.hF * b.fs)) + (grid.ij * b.fu)) + (grid.h$ * b.ft)) + (grid.g_ * b.fr)) + (grid.iM * b.fv)) + (grid.fV * b.cH)) + (grid.jc * b.fw);
		var copyPoints = (((grid.f6 + grid.f7) + grid.fU) + grid.fV) * b.cH;
		var commentPoints = (((((((grid.gD * b.fq) + (grid.hE * b.fs)) + (grid.ii * b.fu)) + (grid.h_ * b.ft)) + (grid.gZ * b.fr)) + (grid.iL * b.fv)) + (grid.fU * b.cH)) + (grid.jb * b.fw);
		return {e9: ((((((formattingPoints + lowPoints) + mediumLowPoints) + mediumHighPoints) + highPoints) + movePoints) + copyPoints) + newPoints, fH: commentPoints, f5: copyPoints, gh: docPoints, gQ: formattingPoints, ha: highPoints, hR: lowPoints, ib: mediumHighPoints, iv: mediumLowPoints, iY: movePoints, jo: newPoints, jS: productionPoints, kr: testPoints};
	});
var $author$project$Model$neutralContentGrid = function (b) {
	return {f_: b.f_, f$: b.f$, f0: b.f0, gJ: b.gJ, gK: b.gK, gL: b.gL, g3: b.g3, g4: b.g4, g5: b.g5, hK: b.hK, hL: b.hL, hM: b.hM, h4: b.h4, h5: b.h5, h6: b.h6, io: b.io, ip: b.ip, iq: b.iq, iR: b.iR, iS: b.iS, iT: b.iT, jh: b.jh, ji: b.ji, jj: b.jj};
};
var $author$project$Model$rawScoringGrid = function (b) {
	return {fU: b.fU, fV: b.fV, f6: b.f6, f7: b.f7, gD: b.gD, gE: b.gE, gR: b.gR, gS: b.gS, gZ: b.gZ, g_: b.g_, hb: b.hb, hc: b.hc, hE: b.hE, hF: b.hF, hS: b.hS, hT: b.hT, h_: b.h_, h$: b.h$, ic: b.ic, id: b.id, ii: b.ii, ij: b.ij, iw: b.iw, ix: b.ix, iL: b.iL, iM: b.iM, iZ: b.iZ, i_: b.i_, jb: b.jb, jc: b.jc, jp: b.jp, jq: b.jq};
};
var $author$project$Model$rawScoringGridByShape = function (b) {
	return {fQ: b.fQ, fR: b.fR, fS: b.fS, fT: b.fT, fW: b.fW, fX: b.fX, fY: b.fY, fZ: b.fZ, f1: b.f1, f2: b.f2, f3: b.f3, f4: b.f4, gz: b.gz, gA: b.gA, gB: b.gB, gC: b.gC, gF: b.gF, gG: b.gG, gH: b.gH, gI: b.gI, gM: b.gM, gN: b.gN, gO: b.gO, gP: b.gP, gV: b.gV, gW: b.gW, gX: b.gX, gY: b.gY, g$: b.g$, g0: b.g0, g1: b.g1, g2: b.g2, g6: b.g6, g7: b.g7, g8: b.g8, g9: b.g9, hA: b.hA, hB: b.hB, hC: b.hC, hD: b.hD, hG: b.hG, hH: b.hH, hI: b.hI, hJ: b.hJ, hN: b.hN, hO: b.hO, hP: b.hP, hQ: b.hQ, hW: b.hW, hX: b.hX, hY: b.hY, hZ: b.hZ, h0: b.h0, h1: b.h1, h2: b.h2, h3: b.h3, h7: b.h7, h8: b.h8, h9: b.h9, ia: b.ia, ie: b.ie, $8: b.$8, ig: b.ig, ih: b.ih, ik: b.ik, il: b.il, im: b.im, $9: b.$9, ir: b.ir, is: b.is, it: b.it, iu: b.iu, iH: b.iH, iI: b.iI, iJ: b.iJ, iK: b.iK, iN: b.iN, iO: b.iO, iP: b.iP, iQ: b.iQ, iU: b.iU, iV: b.iV, iW: b.iW, iX: b.iX, i7: b.i7, i8: b.i8, i9: b.i9, ja: b.ja, jd: b.jd, je: b.je, jf: b.jf, jg: b.jg, jk: b.jk, jl: b.jl, jm: b.jm, jn: b.jn};
};
var $author$project$Score$redistributeContentCell = F5(
	function (liveFactorComment, liveFactorDoc, neutralComment, neutralDoc, neutralCode) {
		var total = (neutralComment + neutralDoc) + neutralCode;
		var denom = ((liveFactorComment * neutralComment) + (liveFactorDoc * neutralDoc)) + neutralCode;
		if (denom > 0) {
			var doc = (total * (liveFactorDoc * neutralDoc)) / denom;
			var comment = (total * (liveFactorComment * neutralComment)) / denom;
			return _Utils_Tuple3(comment, doc, (total - comment) - doc);
		} else {
			return _Utils_Tuple3(0, 0, total);
		}
	});
var $author$project$Score$splitCodeByExistingRatio = F3(
	function (baseProduction, baseTest, code) {
		var codeTotal = baseProduction + baseTest;
		return (codeTotal > 0) ? _Utils_Tuple2(code * (baseProduction / codeTotal), code * (baseTest / codeTotal)) : _Utils_Tuple2(code, 0);
	});
var $author$project$Score$redistributeContent = F3(
	function (factors, neutral, base) {
		var bucket = F5(
			function (baseProduction, baseTest, neutralComment, neutralDoc, neutralCode) {
				var _v0 = A5($author$project$Score$redistributeContentCell, factors.gr, factors.gs, neutralComment, neutralDoc, neutralCode);
				var comment = _v0.a;
				var doc = _v0.b;
				var code = _v0.c;
				var _v1 = A3($author$project$Score$splitCodeByExistingRatio, baseProduction, baseTest, code);
				var production = _v1.a;
				var test = _v1.b;
				return {cM: comment, al: doc, jQ: production, kp: test};
			});
		var copy_ = A5(bucket, base.f6, base.f7, neutral.f$, neutral.f0, neutral.f_);
		var formatting_ = A5(bucket, base.gR, base.gS, neutral.gK, neutral.gL, neutral.gJ);
		var high_ = A5(bucket, base.hb, base.hc, neutral.g4, neutral.g5, neutral.g3);
		var low_ = A5(bucket, base.hS, base.hT, neutral.hL, neutral.hM, neutral.hK);
		var mediumHigh_ = A5(bucket, base.ic, base.id, neutral.h5, neutral.h6, neutral.h4);
		var mediumLow_ = A5(bucket, base.iw, base.ix, neutral.ip, neutral.iq, neutral.io);
		var move_ = A5(bucket, base.iZ, base.i_, neutral.iS, neutral.iT, neutral.iR);
		var new_ = A5(bucket, base.jp, base.jq, neutral.ji, neutral.jj, neutral.jh);
		return {fU: copy_.cM, fV: copy_.al, f6: copy_.jQ, f7: copy_.kp, gD: formatting_.cM, gE: formatting_.al, gR: formatting_.jQ, gS: formatting_.kp, gZ: high_.cM, g_: high_.al, hb: high_.jQ, hc: high_.kp, hE: low_.cM, hF: low_.al, hS: low_.jQ, hT: low_.kp, h_: mediumHigh_.cM, h$: mediumHigh_.al, ic: mediumHigh_.jQ, id: mediumHigh_.kp, ii: mediumLow_.cM, ij: mediumLow_.al, iw: mediumLow_.jQ, ix: mediumLow_.kp, iL: move_.cM, iM: move_.al, iZ: move_.jQ, i_: move_.kp, jb: new_.cM, jc: new_.al, jp: new_.jQ, jq: new_.kp};
	});
var $author$project$Score$traceabilityPoints = F4(
	function (addedRemovedCount, relocatedCount, liveTraceabilityWeight, liveBucketMove) {
		return (addedRemovedCount * liveTraceabilityWeight) + (relocatedCount * liveBucketMove);
	});
var $author$project$Score$applyLiveWeights = F7(
	function (liveBuckets, liveComplexity, liveContentFactors, liveFactorProduction, liveFactorTest, liveTraceabilityWeight, breakdown) {
		var complexityAdjusted = function () {
			if (!liveComplexity.$) {
				var w = liveComplexity.a;
				return A2(
					$author$project$Score$applyShapeComplexity,
					w,
					$author$project$Model$rawScoringGridByShape(breakdown));
			} else {
				return $author$project$Model$rawScoringGrid(breakdown);
			}
		}();
		var grid = function () {
			if (!liveContentFactors.$) {
				var factors = liveContentFactors.a;
				return A3(
					$author$project$Score$redistributeContent,
					factors,
					$author$project$Model$neutralContentGrid(breakdown),
					complexityAdjusted);
			} else {
				return complexityAdjusted;
			}
		}();
		var p = A2($author$project$Score$breakdownPoints, liveBuckets, grid);
		return _Utils_update(
			breakdown,
			{
				e9: p.e9,
				fH: p.fH,
				f5: p.f5,
				gh: p.gh,
				gQ: p.gQ,
				ha: p.ha,
				hR: p.hR,
				ib: p.ib,
				iv: p.iv,
				iY: p.iY,
				jo: p.jo,
				jS: p.jS * liveFactorProduction,
				kr: p.kr * liveFactorTest,
				kM: A4($author$project$Score$traceabilityPoints, breakdown.kL, breakdown.kN, liveTraceabilityWeight, liveBuckets.fv)
			});
	});
var $author$project$Score$previewFromReport = F3(
	function (report, live, scanned) {
		var complexity = $elm$core$Maybe$Just(
			A2($elm$core$Maybe$withDefault, report.cN, live.cN));
		var novelty = A7($author$project$Score$applyLiveWeights, live.fx, complexity, $elm$core$Maybe$Nothing, 1, 1, live.kK, scanned);
		var content = (_Utils_eq(report.bH.gr, live.bH.gr) && _Utils_eq(report.bH.gs, live.bH.gs)) ? novelty : A7(
			$author$project$Score$applyLiveWeights,
			live.fx,
			complexity,
			$elm$core$Maybe$Just(live.bH),
			1,
			1,
			live.kK,
			scanned);
		var contentTotal = ((content.jS + content.kr) + content.fH) + content.gh;
		var baseline = A7(
			$author$project$Score$applyLiveWeights,
			report.fx,
			$elm$core$Maybe$Just(report.cN),
			$elm$core$Maybe$Nothing,
			report.bH.gt,
			report.bH.gu,
			report.kK.kO,
			scanned);
		var bucket = F2(
			function (weight, pick) {
				return (!weight(report.fx)) ? pick(novelty) : ((pick(baseline) > 0) ? (pick(scanned) * (pick(novelty) / pick(baseline))) : ((pick(scanned) * (weight(live.fx) / weight(report.fx))) + pick(novelty)));
			});
		var buckets = _Utils_update(
			scanned,
			{
				f5: A2(
					bucket,
					function ($) {
						return $.cH;
					},
					function ($) {
						return $.f5;
					}),
				gQ: A2(
					bucket,
					function ($) {
						return $.fq;
					},
					function ($) {
						return $.gQ;
					}),
				ha: A2(
					bucket,
					function ($) {
						return $.fr;
					},
					function ($) {
						return $.ha;
					}),
				hR: A2(
					bucket,
					function ($) {
						return $.fs;
					},
					function ($) {
						return $.hR;
					}),
				ib: A2(
					bucket,
					function ($) {
						return $.ft;
					},
					function ($) {
						return $.ib;
					}),
				iv: A2(
					bucket,
					function ($) {
						return $.fu;
					},
					function ($) {
						return $.iv;
					}),
				iY: A2(
					bucket,
					function ($) {
						return $.fv;
					},
					function ($) {
						return $.iY;
					}),
				jo: A2(
					bucket,
					function ($) {
						return $.fw;
					},
					function ($) {
						return $.jo;
					})
			});
		var contentDelta = F2(
			function (factor, pick) {
				return A2(
					$elm$core$Basics$max,
					0,
					pick(scanned) + ((factor * pick(content)) - pick(baseline)));
			});
		var added = ((((((buckets.gQ + buckets.hR) + buckets.iv) + buckets.ib) + buckets.ha) + buckets.iY) + buckets.f5) + buckets.jo;
		var allocate = function (replayed) {
			return (contentTotal > 0) ? (added * (replayed / contentTotal)) : 0;
		};
		var production = allocate(content.jS);
		var test = allocate(content.kr);
		return _Utils_Tuple2(
			_Utils_update(
				buckets,
				{
					e9: added,
					fH: A2(
						contentDelta,
						1,
						function ($) {
							return $.fH;
						}),
					gh: A2(
						contentDelta,
						1,
						function ($) {
							return $.gh;
						}),
					jS: (!live.bH.gt) ? 0 : A2(
						contentDelta,
						live.bH.gt,
						function ($) {
							return $.jS;
						}),
					kr: (!live.bH.gu) ? 0 : A2(
						contentDelta,
						live.bH.gu,
						function ($) {
							return $.kr;
						}),
					kM: A2($elm$core$Basics$max, 0, scanned.kM + (novelty.kM - baseline.kM))
				}),
			_Utils_Tuple3(
				production * live.bH.gt,
				test * live.bH.gu,
				A2($elm$core$Basics$max, 0, (added - production) - test)));
	});
var $author$project$Modern$Scoring$score = F3(
	function (weights, panel, prs) {
		var custom = A2($author$project$Modern$Scoring$isCustom, weights, panel);
		return A2(
			$elm$core$List$map,
			function (pr) {
				var _v0 = pr.cu;
				if (!_v0.$) {
					var info = _v0.a;
					var _v1 = info.cG;
					if (!_v1.$) {
						var b = _v1.a;
						var _v2 = A3(
							$author$project$Score$previewFromReport,
							weights,
							{
								fx: A2($author$project$WeightsPanel$effectiveBuckets, weights.fx, panel),
								cN: $author$project$WeightsPanel$liveComplexity(panel),
								bH: A2($author$project$WeightsPanel$effectiveContentFactors, weights.bH, panel),
								kK: A2($author$project$WeightsPanel$effectiveTraceabilityWeight, weights.kK.kO, panel)
							},
							b);
						var next = _v2.a;
						var _v3 = _v2.b;
						var production = _v3.a;
						var test = _v3.b;
						var other = _v3.c;
						return _Utils_update(
							pr,
							{
								cy: $elm$core$Maybe$Just(
									A3($author$project$Modern$Data$AddedPoints, production, test, other)),
								cu: custom ? $elm$core$Maybe$Just(
									_Utils_update(
										info,
										{
											cG: $elm$core$Maybe$Just(next),
											jK: $elm$core$Maybe$Just(next.e9),
											jL: $elm$core$Maybe$Just(next.jZ)
										})) : pr.cu
							});
					} else {
						return pr;
					}
				} else {
					return pr;
				}
			},
			prs);
	});
var $elm$core$Result$withDefault = F2(
	function (def, result) {
		if (!result.$) {
			var a = result.a;
			return a;
		} else {
			return def;
		}
	});
var $author$project$ReportApp$init = function (flags) {
	var decoded = $author$project$Modern$PageData$decode(flags.b7);
	var saved = A2(
		$elm$core$Maybe$andThen,
		function (d) {
			return A2(
				$elm$core$Maybe$andThen,
				$author$project$Modern$Scoring$decodeSaved(d.kZ.fx),
				flags.ce);
		},
		$elm$core$Result$toMaybe(decoded));
	var panel = A2($elm$core$Maybe$withDefault, $author$project$WeightsPanel$init, saved);
	return _Utils_Tuple2(
		{
			cL: 0,
			aN: decoded,
			x: $elm$core$Maybe$Nothing,
			a4: '',
			V: A2(
				$elm$core$Result$withDefault,
				{bo: '', bD: '', eV: $elm$core$Set$empty},
				A2(
					$elm$core$Result$map,
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.j$;
						},
						$author$project$Modern$Stats$allFilters),
					decoded)),
			bp: 0,
			am: _List_Nil,
			d$: 0,
			af: panel,
			bv: 0,
			N: $author$project$Modern$Route$Overview,
			a9: saved,
			av: A2(
				$elm$core$Result$withDefault,
				_List_Nil,
				A2(
					$elm$core$Result$map,
					function (d) {
						return A3($author$project$Modern$Scoring$score, d.kZ, panel, d.j$.bx);
					},
					decoded)),
			ep: false,
			eq: '',
			ba: false,
			ai: $elm$core$Maybe$Nothing,
			aH: 250,
			aU: '',
			eI: A2($author$project$Modern$Theme$initial, flags.cd, flags.co)
		},
		$elm$core$Platform$Cmd$none);
};
var $author$project$ReportApp$BackToFiles = {$: 13};
var $author$project$ReportApp$Close = {$: 16};
var $author$project$ReportApp$FocusSearch = {$: 17};
var $author$project$ReportApp$SelectFile = function (a) {
	return {$: 12, a: a};
};
var $elm$json$Json$Decode$at = F2(
	function (fields, decoder) {
		return A3($elm$core$List$foldr, $elm$json$Json$Decode$field, decoder, fields);
	});
var $elm$core$List$any = F2(
	function (isOkay, list) {
		any:
		while (true) {
			if (!list.b) {
				return false;
			} else {
				var x = list.a;
				var xs = list.b;
				if (isOkay(x)) {
					return true;
				} else {
					var $temp$isOkay = isOkay,
						$temp$list = xs;
					isOkay = $temp$isOkay;
					list = $temp$list;
					continue any;
				}
			}
		}
	});
var $elm$core$List$member = F2(
	function (x, xs) {
		return A2(
			$elm$core$List$any,
			function (a) {
				return _Utils_eq(a, x);
			},
			xs);
	});
var $elm$browser$Browser$Events$Document = 0;
var $elm$browser$Browser$Events$MySub = F3(
	function (a, b, c) {
		return {$: 0, a: a, b: b, c: c};
	});
var $elm$browser$Browser$Events$State = F2(
	function (subs, pids) {
		return {d2: pids, eD: subs};
	});
var $elm$browser$Browser$Events$init = $elm$core$Task$succeed(
	A2($elm$browser$Browser$Events$State, _List_Nil, $elm$core$Dict$empty));
var $elm$browser$Browser$Events$nodeToKey = function (node) {
	if (!node) {
		return 'd_';
	} else {
		return 'w_';
	}
};
var $elm$browser$Browser$Events$addKey = function (sub) {
	var node = sub.a;
	var name = sub.b;
	return _Utils_Tuple2(
		_Utils_ap(
			$elm$browser$Browser$Events$nodeToKey(node),
			name),
		sub);
};
var $elm$core$Process$kill = _Scheduler_kill;
var $elm$core$Dict$foldl = F3(
	function (func, acc, dict) {
		foldl:
		while (true) {
			if (dict.$ === -2) {
				return acc;
			} else {
				var key = dict.b;
				var value = dict.c;
				var left = dict.d;
				var right = dict.e;
				var $temp$func = func,
					$temp$acc = A3(
					func,
					key,
					value,
					A3($elm$core$Dict$foldl, func, acc, left)),
					$temp$dict = right;
				func = $temp$func;
				acc = $temp$acc;
				dict = $temp$dict;
				continue foldl;
			}
		}
	});
var $elm$core$Dict$merge = F6(
	function (leftStep, bothStep, rightStep, leftDict, rightDict, initialResult) {
		var stepState = F3(
			function (rKey, rValue, _v0) {
				stepState:
				while (true) {
					var list = _v0.a;
					var result = _v0.b;
					if (!list.b) {
						return _Utils_Tuple2(
							list,
							A3(rightStep, rKey, rValue, result));
					} else {
						var _v2 = list.a;
						var lKey = _v2.a;
						var lValue = _v2.b;
						var rest = list.b;
						if (_Utils_cmp(lKey, rKey) < 0) {
							var $temp$rKey = rKey,
								$temp$rValue = rValue,
								$temp$_v0 = _Utils_Tuple2(
								rest,
								A3(leftStep, lKey, lValue, result));
							rKey = $temp$rKey;
							rValue = $temp$rValue;
							_v0 = $temp$_v0;
							continue stepState;
						} else {
							if (_Utils_cmp(lKey, rKey) > 0) {
								return _Utils_Tuple2(
									list,
									A3(rightStep, rKey, rValue, result));
							} else {
								return _Utils_Tuple2(
									rest,
									A4(bothStep, lKey, lValue, rValue, result));
							}
						}
					}
				}
			});
		var _v3 = A3(
			$elm$core$Dict$foldl,
			stepState,
			_Utils_Tuple2(
				$elm$core$Dict$toList(leftDict),
				initialResult),
			rightDict);
		var leftovers = _v3.a;
		var intermediateResult = _v3.b;
		return A3(
			$elm$core$List$foldl,
			F2(
				function (_v4, result) {
					var k = _v4.a;
					var v = _v4.b;
					return A3(leftStep, k, v, result);
				}),
			intermediateResult,
			leftovers);
	});
var $elm$browser$Browser$Events$Event = F2(
	function (key, event) {
		return {db: event, ho: key};
	});
var $elm$core$Platform$sendToSelf = _Platform_sendToSelf;
var $elm$browser$Browser$Events$spawn = F3(
	function (router, key, _v0) {
		var node = _v0.a;
		var name = _v0.b;
		var actualNode = function () {
			if (!node) {
				return _Browser_doc;
			} else {
				return _Browser_window;
			}
		}();
		return A2(
			$elm$core$Task$map,
			function (value) {
				return _Utils_Tuple2(key, value);
			},
			A3(
				_Browser_on,
				actualNode,
				name,
				function (event) {
					return A2(
						$elm$core$Platform$sendToSelf,
						router,
						A2($elm$browser$Browser$Events$Event, key, event));
				}));
	});
var $elm$core$Dict$union = F2(
	function (t1, t2) {
		return A3($elm$core$Dict$foldl, $elm$core$Dict$insert, t2, t1);
	});
var $elm$browser$Browser$Events$onEffects = F3(
	function (router, subs, state) {
		var stepRight = F3(
			function (key, sub, _v6) {
				var deads = _v6.a;
				var lives = _v6.b;
				var news = _v6.c;
				return _Utils_Tuple3(
					deads,
					lives,
					A2(
						$elm$core$List$cons,
						A3($elm$browser$Browser$Events$spawn, router, key, sub),
						news));
			});
		var stepLeft = F3(
			function (_v4, pid, _v5) {
				var deads = _v5.a;
				var lives = _v5.b;
				var news = _v5.c;
				return _Utils_Tuple3(
					A2($elm$core$List$cons, pid, deads),
					lives,
					news);
			});
		var stepBoth = F4(
			function (key, pid, _v2, _v3) {
				var deads = _v3.a;
				var lives = _v3.b;
				var news = _v3.c;
				return _Utils_Tuple3(
					deads,
					A3($elm$core$Dict$insert, key, pid, lives),
					news);
			});
		var newSubs = A2($elm$core$List$map, $elm$browser$Browser$Events$addKey, subs);
		var _v0 = A6(
			$elm$core$Dict$merge,
			stepLeft,
			stepBoth,
			stepRight,
			state.d2,
			$elm$core$Dict$fromList(newSubs),
			_Utils_Tuple3(_List_Nil, $elm$core$Dict$empty, _List_Nil));
		var deadPids = _v0.a;
		var livePids = _v0.b;
		var makeNewPids = _v0.c;
		return A2(
			$elm$core$Task$andThen,
			function (pids) {
				return $elm$core$Task$succeed(
					A2(
						$elm$browser$Browser$Events$State,
						newSubs,
						A2(
							$elm$core$Dict$union,
							livePids,
							$elm$core$Dict$fromList(pids))));
			},
			A2(
				$elm$core$Task$andThen,
				function (_v1) {
					return $elm$core$Task$sequence(makeNewPids);
				},
				$elm$core$Task$sequence(
					A2($elm$core$List$map, $elm$core$Process$kill, deadPids))));
	});
var $elm$browser$Browser$Events$onSelfMsg = F3(
	function (router, _v0, state) {
		var key = _v0.ho;
		var event = _v0.db;
		var toMessage = function (_v2) {
			var subKey = _v2.a;
			var _v3 = _v2.b;
			var node = _v3.a;
			var name = _v3.b;
			var decoder = _v3.c;
			return _Utils_eq(subKey, key) ? A2(_Browser_decodeEvent, decoder, event) : $elm$core$Maybe$Nothing;
		};
		var messages = A2($elm$core$List$filterMap, toMessage, state.eD);
		return A2(
			$elm$core$Task$andThen,
			function (_v1) {
				return $elm$core$Task$succeed(state);
			},
			$elm$core$Task$sequence(
				A2(
					$elm$core$List$map,
					$elm$core$Platform$sendToApp(router),
					messages)));
	});
var $elm$browser$Browser$Events$subMap = F2(
	function (func, _v0) {
		var node = _v0.a;
		var name = _v0.b;
		var decoder = _v0.c;
		return A3(
			$elm$browser$Browser$Events$MySub,
			node,
			name,
			A2($elm$json$Json$Decode$map, func, decoder));
	});
_Platform_effectManagers['Browser.Events'] = _Platform_createManager($elm$browser$Browser$Events$init, $elm$browser$Browser$Events$onEffects, $elm$browser$Browser$Events$onSelfMsg, 0, $elm$browser$Browser$Events$subMap);
var $elm$browser$Browser$Events$subscription = _Platform_leaf('Browser.Events');
var $elm$browser$Browser$Events$on = F3(
	function (node, name, decoder) {
		return $elm$browser$Browser$Events$subscription(
			A3($elm$browser$Browser$Events$MySub, node, name, decoder));
	});
var $elm$browser$Browser$Events$onKeyDown = A2($elm$browser$Browser$Events$on, 0, 'keydown');
var $author$project$ReportApp$keyboard = function (model) {
	return $elm$browser$Browser$Events$onKeyDown(
		A2(
			$elm$json$Json$Decode$andThen,
			function (_v0) {
				var key = _v0.a;
				var tag = _v0.b;
				if ((key === 'Escape') && (!_Utils_eq(model.x, $elm$core$Maybe$Nothing))) {
					var _v1 = model.x;
					if (((!_v1.$) && (!_v1.a.$)) && (!_v1.a.b.$)) {
						var _v2 = _v1.a;
						return $elm$json$Json$Decode$succeed(
							$author$project$ReportApp$SelectFile($elm$core$Maybe$Nothing));
					} else {
						return $elm$json$Json$Decode$succeed($author$project$ReportApp$Close);
					}
				} else {
					if ((key === 'Escape') && (!_Utils_eq(model.ai, $elm$core$Maybe$Nothing))) {
						return $elm$json$Json$Decode$succeed($author$project$ReportApp$BackToFiles);
					} else {
						if ((key === '/') && (!A2(
							$elm$core$List$member,
							tag,
							_List_fromArray(
								['INPUT', 'SELECT', 'TEXTAREA'])))) {
							return $elm$json$Json$Decode$succeed($author$project$ReportApp$FocusSearch);
						} else {
							return $elm$json$Json$Decode$fail('Not a report shortcut');
						}
					}
				}
			},
			A3(
				$elm$json$Json$Decode$map2,
				$elm$core$Tuple$pair,
				A2($elm$json$Json$Decode$field, 'key', $elm$json$Json$Decode$string),
				A2(
					$elm$json$Json$Decode$at,
					_List_fromArray(
						['target', 'tagName']),
					$elm$json$Json$Decode$string))));
};
var $author$project$ReportApp$storageResult = _Platform_incomingPort(
	'storageResult',
	A2(
		$elm$json$Json$Decode$andThen,
		function (value) {
			return A2(
				$elm$json$Json$Decode$andThen,
				function (ok) {
					return A2(
						$elm$json$Json$Decode$andThen,
						function (key) {
							return $elm$json$Json$Decode$succeed(
								{ho: key, dX: ok, aW: value});
						},
						A2($elm$json$Json$Decode$field, 'key', $elm$json$Json$Decode$string));
				},
				A2($elm$json$Json$Decode$field, 'ok', $elm$json$Json$Decode$bool));
		},
		A2(
			$elm$json$Json$Decode$field,
			'value',
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						$elm$json$Json$Decode$null($elm$core$Maybe$Nothing),
						A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, $elm$json$Json$Decode$string)
					])))));
var $author$project$ReportApp$Details = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $author$project$ReportApp$NoOp = {$: 18};
var $author$project$Modern$Route$People = {$: 1};
var $author$project$ReportApp$Weights = {$: 1};
var $elm$core$Task$onError = _Scheduler_onError;
var $elm$core$Task$attempt = F2(
	function (resultToMessage, task) {
		return $elm$core$Task$command(
			A2(
				$elm$core$Task$onError,
				A2(
					$elm$core$Basics$composeL,
					A2($elm$core$Basics$composeL, $elm$core$Task$succeed, resultToMessage),
					$elm$core$Result$Err),
				A2(
					$elm$core$Task$andThen,
					A2(
						$elm$core$Basics$composeL,
						A2($elm$core$Basics$composeL, $elm$core$Task$succeed, resultToMessage),
						$elm$core$Result$Ok),
					task)));
	});
var $author$project$ReportApp$currentPr = F2(
	function (prs, pr) {
		return A2(
			$elm$core$Maybe$withDefault,
			pr,
			$elm$core$List$head(
				A2(
					$elm$core$List$filter,
					function (candidate) {
						return _Utils_eq(candidate.eg, pr.eg) && _Utils_eq(candidate.bP, pr.bP);
					},
					prs)));
	});
var $elm$json$Json$Encode$float = _Json_wrap;
var $elm$json$Json$Encode$object = function (pairs) {
	return _Json_wrap(
		A3(
			$elm$core$List$foldl,
			F2(
				function (_v0, obj) {
					var k = _v0.a;
					var v = _v0.b;
					return A3(_Json_addField, k, v, obj);
				}),
			_Json_emptyObject(0),
			pairs));
};
var $author$project$Generated$Types$bucketWeightsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'bucket_formatting',
				$elm$json$Json$Encode$float(struct.fq)),
				_Utils_Tuple2(
				'bucket_low',
				$elm$json$Json$Encode$float(struct.fs)),
				_Utils_Tuple2(
				'bucket_medium_low',
				$elm$json$Json$Encode$float(struct.fu)),
				_Utils_Tuple2(
				'bucket_medium_high',
				$elm$json$Json$Encode$float(struct.ft)),
				_Utils_Tuple2(
				'bucket_high',
				$elm$json$Json$Encode$float(struct.fr)),
				_Utils_Tuple2(
				'bucket_move',
				$elm$json$Json$Encode$float(struct.fv)),
				_Utils_Tuple2(
				'bucket_copy',
				$elm$json$Json$Encode$float(struct.cH)),
				_Utils_Tuple2(
				'bucket_new',
				$elm$json$Json$Encode$float(struct.fw)),
				_Utils_Tuple2(
				'threshold_low',
				$elm$json$Json$Encode$float(struct.kt)),
				_Utils_Tuple2(
				'threshold_medium_low',
				$elm$json$Json$Encode$float(struct.ku)),
				_Utils_Tuple2(
				'threshold_medium_high',
				$elm$json$Json$Encode$float(struct.eJ))
			]));
};
var $author$project$Generated$Types$complexityWeightsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'complexity_plain',
				$elm$json$Json$Encode$float(struct.fM)),
				_Utils_Tuple2(
				'complexity_branch',
				$elm$json$Json$Encode$float(struct.fJ)),
				_Utils_Tuple2(
				'complexity_nested',
				$elm$json$Json$Encode$float(struct.fL)),
				_Utils_Tuple2(
				'complexity_cap',
				$elm$json$Json$Encode$float(struct.fK)),
				_Utils_Tuple2(
				'tokens_per_unit',
				$elm$json$Json$Encode$float(struct.kF))
			]));
};
var $author$project$Generated$Types$contentFactorsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'factor_production',
				$elm$json$Json$Encode$float(struct.gt)),
				_Utils_Tuple2(
				'factor_test',
				$elm$json$Json$Encode$float(struct.gu)),
				_Utils_Tuple2(
				'factor_comment',
				$elm$json$Json$Encode$float(struct.gr)),
				_Utils_Tuple2(
				'factor_doc',
				$elm$json$Json$Encode$float(struct.gs)),
				_Utils_Tuple2(
				'factor_blank',
				$elm$json$Json$Encode$float(struct.gq)),
				_Utils_Tuple2(
				'removed_content_weight',
				$elm$json$Json$Encode$float(struct.jY))
			]));
};
var $elm$json$Json$Encode$int = _Json_wrap;
var $elm$json$Json$Encode$null = _Json_encodeNull;
var $author$project$Modern$Scoring$nullable = function (encode) {
	return A2(
		$elm$core$Basics$composeR,
		$elm$core$Maybe$map(encode),
		$elm$core$Maybe$withDefault($elm$json$Json$Encode$null));
};
var $author$project$Modern$Scoring$encodeSaved = function (panel) {
	return A2(
		$elm$json$Json$Encode$encode,
		0,
		$elm$json$Json$Encode$object(
			_List_fromArray(
				[
					_Utils_Tuple2(
					'version',
					$elm$json$Json$Encode$int(1)),
					_Utils_Tuple2(
					'buckets',
					A2($author$project$Modern$Scoring$nullable, $author$project$Generated$Types$bucketWeightsEncoder, panel.dD)),
					_Utils_Tuple2(
					'traceability_weight',
					A2($author$project$Modern$Scoring$nullable, $elm$json$Json$Encode$float, panel.dG)),
					_Utils_Tuple2(
					'complexity',
					A2($author$project$Modern$Scoring$nullable, $author$project$Generated$Types$complexityWeightsEncoder, panel.dE)),
					_Utils_Tuple2(
					'content',
					A2($author$project$Modern$Scoring$nullable, $author$project$Generated$Types$contentFactorsEncoder, panel.dF))
				])));
};
var $elm$browser$Browser$Dom$focus = _Browser_call('focus');
var $elm$core$Dict$member = F2(
	function (key, dict) {
		var _v0 = A2($elm$core$Dict$get, key, dict);
		if (!_v0.$) {
			return true;
		} else {
			return false;
		}
	});
var $author$project$Modern$SourceReview$hasFile = F3(
	function (index, pr, path) {
		return A2(
			$elm$core$Maybe$withDefault,
			false,
			A2(
				$elm$core$Maybe$map,
				$elm$core$Dict$member(path),
				A2(
					$elm$core$Dict$get,
					_Utils_Tuple2(pr.eg, pr.bP),
					index)));
	});
var $author$project$ReportApp$historyLimit = 50;
var $elm$core$Maybe$map2 = F3(
	function (func, ma, mb) {
		if (ma.$ === 1) {
			return $elm$core$Maybe$Nothing;
		} else {
			var a = ma.a;
			if (mb.$ === 1) {
				return $elm$core$Maybe$Nothing;
			} else {
				var b = mb.a;
				return $elm$core$Maybe$Just(
					A2(func, a, b));
			}
		}
	});
var $elm$core$Set$member = F2(
	function (key, _v0) {
		var dict = _v0;
		return A2($elm$core$Dict$member, key, dict);
	});
var $elm$core$Maybe$destruct = F3(
	function (_default, func, maybe) {
		if (!maybe.$) {
			var a = maybe.a;
			return func(a);
		} else {
			return _default;
		}
	});
var $elm$json$Json$Encode$string = _Json_wrap;
var $author$project$ReportApp$persist = _Platform_outgoingPort(
	'persist',
	function ($) {
		return $elm$json$Json$Encode$object(
			_List_fromArray(
				[
					_Utils_Tuple2(
					'key',
					$elm$json$Json$Encode$string($.ho)),
					_Utils_Tuple2(
					'value',
					function ($) {
						return A3($elm$core$Maybe$destruct, $elm$json$Json$Encode$null, $elm$json$Json$Encode$string, $);
					}($.aW))
				]));
	});
var $author$project$Modern$Scoring$savedKey = 'bb_loc_report_saved_weights';
var $elm$browser$Browser$Dom$setViewport = _Browser_setViewport;
var $author$project$Modern$Theme$storageKey = 'bb_loc_report_theme';
var $elm$core$List$takeReverse = F3(
	function (n, list, kept) {
		takeReverse:
		while (true) {
			if (n <= 0) {
				return kept;
			} else {
				if (!list.b) {
					return kept;
				} else {
					var x = list.a;
					var xs = list.b;
					var $temp$n = n - 1,
						$temp$list = xs,
						$temp$kept = A2($elm$core$List$cons, x, kept);
					n = $temp$n;
					list = $temp$list;
					kept = $temp$kept;
					continue takeReverse;
				}
			}
		}
	});
var $elm$core$List$takeTailRec = F2(
	function (n, list) {
		return $elm$core$List$reverse(
			A3($elm$core$List$takeReverse, n, list, _List_Nil));
	});
var $elm$core$List$takeFast = F3(
	function (ctr, n, list) {
		if (n <= 0) {
			return _List_Nil;
		} else {
			var _v0 = _Utils_Tuple2(n, list);
			_v0$1:
			while (true) {
				_v0$5:
				while (true) {
					if (!_v0.b.b) {
						return list;
					} else {
						if (_v0.b.b.b) {
							switch (_v0.a) {
								case 1:
									break _v0$1;
								case 2:
									var _v2 = _v0.b;
									var x = _v2.a;
									var _v3 = _v2.b;
									var y = _v3.a;
									return _List_fromArray(
										[x, y]);
								case 3:
									if (_v0.b.b.b.b) {
										var _v4 = _v0.b;
										var x = _v4.a;
										var _v5 = _v4.b;
										var y = _v5.a;
										var _v6 = _v5.b;
										var z = _v6.a;
										return _List_fromArray(
											[x, y, z]);
									} else {
										break _v0$5;
									}
								default:
									if (_v0.b.b.b.b && _v0.b.b.b.b.b) {
										var _v7 = _v0.b;
										var x = _v7.a;
										var _v8 = _v7.b;
										var y = _v8.a;
										var _v9 = _v8.b;
										var z = _v9.a;
										var _v10 = _v9.b;
										var w = _v10.a;
										var tl = _v10.b;
										return (ctr > 1000) ? A2(
											$elm$core$List$cons,
											x,
											A2(
												$elm$core$List$cons,
												y,
												A2(
													$elm$core$List$cons,
													z,
													A2(
														$elm$core$List$cons,
														w,
														A2($elm$core$List$takeTailRec, n - 4, tl))))) : A2(
											$elm$core$List$cons,
											x,
											A2(
												$elm$core$List$cons,
												y,
												A2(
													$elm$core$List$cons,
													z,
													A2(
														$elm$core$List$cons,
														w,
														A3($elm$core$List$takeFast, ctr + 1, n - 4, tl)))));
									} else {
										break _v0$5;
									}
							}
						} else {
							if (_v0.a === 1) {
								break _v0$1;
							} else {
								break _v0$5;
							}
						}
					}
				}
				return list;
			}
			var _v1 = _v0.b;
			var x = _v1.a;
			return _List_fromArray(
				[x]);
		}
	});
var $elm$core$List$take = F2(
	function (n, list) {
		return A3($elm$core$List$takeFast, 0, n, list);
	});
var $author$project$Modern$Theme$toString = function (theme) {
	if (!theme) {
		return 'light';
	} else {
		return 'dark';
	}
};
var $author$project$Modern$Theme$toggle = function (theme) {
	if (!theme) {
		return 1;
	} else {
		return 0;
	}
};
var $author$project$WeightsPanel$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				var b = msg.a;
				return _Utils_update(
					state,
					{
						dD: $elm$core$Maybe$Just(b)
					});
			case 1:
				var w = msg.a;
				return _Utils_update(
					state,
					{
						dG: $elm$core$Maybe$Just(w)
					});
			case 2:
				var c = msg.a;
				return _Utils_update(
					state,
					{
						dE: $elm$core$Maybe$Just(c)
					});
			case 3:
				var f = msg.a;
				return _Utils_update(
					state,
					{
						dF: $elm$core$Maybe$Just(f)
					});
			case 4:
				var t = msg.a;
				return _Utils_update(
					state,
					{
						hx: $elm$core$Maybe$Just(t)
					});
			case 5:
				var t = msg.a;
				return _Utils_update(
					state,
					{
						hw: $elm$core$Maybe$Just(t)
					});
			default:
				return _Utils_update(
					state,
					{dD: $elm$core$Maybe$Nothing, dE: $elm$core$Maybe$Nothing, dF: $elm$core$Maybe$Nothing, hw: $elm$core$Maybe$Nothing, hx: $elm$core$Maybe$Nothing, dG: $elm$core$Maybe$Nothing});
		}
	});
var $author$project$ReportApp$usePanel = F2(
	function (panel, model) {
		return _Utils_update(
			model,
			{
				af: panel,
				av: A2(
					$elm$core$Result$withDefault,
					_List_Nil,
					A2(
						$elm$core$Result$map,
						function (d) {
							return A3($author$project$Modern$Scoring$score, d.kZ, panel, d.j$.bx);
						},
						model.aN)),
				aU: ''
			});
	});
var $author$project$ReportApp$update = F2(
	function (msg, model) {
		switch (msg.$) {
			case 0:
				var route = msg.a;
				return (_Utils_eq(route, model.N) && _Utils_eq(model.ai, $elm$core$Maybe$Nothing)) ? _Utils_Tuple2(model, $elm$core$Platform$Cmd$none) : _Utils_Tuple2(
					_Utils_update(
						model,
						{
							x: $elm$core$Maybe$Nothing,
							am: _Utils_eq(route, model.N) ? model.am : A2(
								$elm$core$List$take,
								$author$project$ReportApp$historyLimit,
								A2($elm$core$List$cons, model.N, model.am)),
							N: route,
							eq: '',
							ai: $elm$core$Maybe$Nothing
						}),
					A2(
						$elm$core$Task$attempt,
						function (_v1) {
							return $author$project$ReportApp$NoOp;
						},
						A2($elm$browser$Browser$Dom$setViewport, 0, 0)));
			case 1:
				var _v2 = model.am;
				if (_v2.b) {
					var previous = _v2.a;
					var rest = _v2.b;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{x: $elm$core$Maybe$Nothing, am: rest, N: previous, eq: '', ai: $elm$core$Maybe$Nothing}),
						A2(
							$elm$core$Task$attempt,
							function (_v3) {
								return $author$project$ReportApp$NoOp;
							},
							A2($elm$browser$Browser$Dom$setViewport, 0, 0)));
				} else {
					return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
				}
			case 2:
				var next = $author$project$Modern$Theme$toggle(model.eI);
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{eI: next}),
					$author$project$ReportApp$persist(
						{
							ho: $author$project$Modern$Theme$storageKey,
							aW: $elm$core$Maybe$Just(
								$author$project$Modern$Theme$toString(next))
						}));
			case 3:
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{ba: !model.ba}),
					$elm$core$Platform$Cmd$none);
			case 4:
				var filters = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{
							V: filters,
							am: _List_Nil,
							N: function () {
								var _v4 = model.N;
								if (_v4.$ === 2) {
									var u = _v4.a;
									return A2($elm$core$Set$member, u, filters.eV) ? model.N : $author$project$Modern$Route$People;
								} else {
									return model.N;
								}
							}()
						}),
					$elm$core$Platform$Cmd$none);
			case 5:
				var s = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{eq: s}),
					$elm$core$Platform$Cmd$none);
			case 6:
				var s = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{a4: s}),
					$elm$core$Platform$Cmd$none);
			case 8:
				var order = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{d$: order}),
					$elm$core$Platform$Cmd$none);
			case 9:
				var metric = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bp: metric}),
					$elm$core$Platform$Cmd$none);
			case 10:
				var order = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bv: order}),
					$elm$core$Platform$Cmd$none);
			case 7:
				var cols = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{cL: cols}),
					$elm$core$Platform$Cmd$none);
			case 11:
				var pr = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{
							x: $elm$core$Maybe$Just(
								A2($author$project$ReportApp$Details, pr, $elm$core$Maybe$Nothing)),
							a4: ''
						}),
					A2(
						$elm$core$Task$attempt,
						function (_v5) {
							return $author$project$ReportApp$NoOp;
						},
						$elm$browser$Browser$Dom$focus('close-drawer')));
			case 12:
				var selected = msg.a;
				var _v6 = model.x;
				if ((!_v6.$) && (!_v6.a.$)) {
					var _v7 = _v6.a;
					var pr = _v7.a;
					var review = A3(
						$elm$core$Maybe$map2,
						$elm$core$Tuple$pair,
						$elm$core$Maybe$Just(pr),
						A2(
							$elm$core$Maybe$andThen,
							function (path) {
								return A2(
									$elm$core$Result$withDefault,
									false,
									A2(
										$elm$core$Result$map,
										function (d) {
											return A3($author$project$Modern$SourceReview$hasFile, d.ke, pr, path);
										},
										model.aN)) ? $elm$core$Maybe$Just(path) : $elm$core$Maybe$Nothing;
							},
							selected));
					return _Utils_Tuple2(
						_Utils_eq(review, $elm$core$Maybe$Nothing) ? _Utils_update(
							model,
							{
								x: $elm$core$Maybe$Just(
									A2($author$project$ReportApp$Details, pr, selected))
							}) : _Utils_update(
							model,
							{x: $elm$core$Maybe$Nothing, ep: false, ai: review, aH: 250}),
						A2(
							$elm$core$Task$attempt,
							function (_v8) {
								return $author$project$ReportApp$NoOp;
							},
							$elm$browser$Browser$Dom$focus(
								function () {
									if (!selected.$) {
										return 'file-evidence-title';
									} else {
										return 'drawer-search';
									}
								}())));
				} else {
					return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
				}
			case 13:
				var _v10 = model.ai;
				if (!_v10.$) {
					var _v11 = _v10.a;
					var pr = _v11.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								x: $elm$core$Maybe$Just(
									A2(
										$author$project$ReportApp$Details,
										A2($author$project$ReportApp$currentPr, model.av, pr),
										$elm$core$Maybe$Nothing)),
								ai: $elm$core$Maybe$Nothing
							}),
						A2(
							$elm$core$Task$attempt,
							function (_v12) {
								return $author$project$ReportApp$NoOp;
							},
							$elm$browser$Browser$Dom$focus('drawer-search')));
				} else {
					return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
				}
			case 14:
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{ep: !model.ep, aH: 250}),
					$elm$core$Platform$Cmd$none);
			case 15:
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{aH: model.aH + 250}),
					$elm$core$Platform$Cmd$none);
			case 19:
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{
							x: $elm$core$Maybe$Just($author$project$ReportApp$Weights)
						}),
					A2(
						$elm$core$Task$attempt,
						function (_v13) {
							return $author$project$ReportApp$NoOp;
						},
						$elm$browser$Browser$Dom$focus('close-drawer')));
			case 20:
				var change = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$ReportApp$usePanel,
						A2($author$project$WeightsPanel$update, change, model.af),
						model),
					$elm$core$Platform$Cmd$none);
			case 21:
				return _Utils_Tuple2(
					model,
					$author$project$ReportApp$persist(
						{
							ho: $author$project$Modern$Scoring$savedKey,
							aW: $elm$core$Maybe$Just(
								$author$project$Modern$Scoring$encodeSaved(model.af))
						}));
			case 22:
				return _Utils_Tuple2(
					model,
					$author$project$ReportApp$persist(
						{ho: $author$project$Modern$Scoring$savedKey, aW: $elm$core$Maybe$Nothing}));
			case 23:
				return _Utils_Tuple2(
					A2(
						$elm$core$Maybe$withDefault,
						model,
						A2(
							$elm$core$Maybe$map,
							function (panel) {
								return A2($author$project$ReportApp$usePanel, panel, model);
							},
							model.a9)),
					$elm$core$Platform$Cmd$none);
			case 24:
				var result = msg.a;
				if (!result.dX) {
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{aU: 'Browser storage is unavailable. Changes apply only to this session.'}),
						$elm$core$Platform$Cmd$none);
				} else {
					if (_Utils_eq(result.ho, $author$project$Modern$Scoring$savedKey)) {
						var saved = A2(
							$elm$core$Maybe$andThen,
							function (d) {
								return A2(
									$elm$core$Maybe$andThen,
									$author$project$Modern$Scoring$decodeSaved(d.kZ.fx),
									result.aW);
							},
							$elm$core$Result$toMaybe(model.aN));
						return _Utils_Tuple2(
							_Utils_update(
								model,
								{
									a9: saved,
									aU: _Utils_eq(saved, $elm$core$Maybe$Nothing) ? 'Saved defaults removed.' : 'Defaults saved in this browser.'
								}),
							$elm$core$Platform$Cmd$none);
					} else {
						return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
					}
				}
			case 16:
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{x: $elm$core$Maybe$Nothing}),
					A2(
						$elm$core$Task$attempt,
						function (_v14) {
							return $author$project$ReportApp$NoOp;
						},
						$elm$browser$Browser$Dom$focus('report-page')));
			case 17:
				return _Utils_Tuple2(
					model,
					A2(
						$elm$core$Task$attempt,
						function (_v15) {
							return $author$project$ReportApp$NoOp;
						},
						$elm$browser$Browser$Dom$focus(
							function () {
								var _v16 = model.x;
								if ((!_v16.$) && (!_v16.a.$)) {
									var _v17 = _v16.a;
									return 'drawer-search';
								} else {
									return 'report-search';
								}
							}())));
			default:
				return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
		}
	});
var $elm$virtual_dom$VirtualDom$attribute = F2(
	function (key, value) {
		return A2(
			_VirtualDom_attribute,
			_VirtualDom_noOnOrFormAction(key),
			_VirtualDom_noJavaScriptOrHtmlUri(value));
	});
var $elm$html$Html$Attributes$attribute = $elm$virtual_dom$VirtualDom$attribute;
var $elm$html$Html$Attributes$stringProperty = F2(
	function (key, string) {
		return A2(
			_VirtualDom_property,
			key,
			$elm$json$Json$Encode$string(string));
	});
var $elm$html$Html$Attributes$class = $elm$html$Html$Attributes$stringProperty('className');
var $elm$html$Html$div = _VirtualDom_node('div');
var $author$project$Modern$Shell$root = function (theme) {
	return $elm$html$Html$div(
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('app'),
				A2(
				$elm$html$Html$Attributes$attribute,
				'data-theme',
				$author$project$Modern$Theme$toString(theme))
			]));
};
var $elm$html$Html$h2 = _VirtualDom_node('h2');
var $elm$html$Html$p = _VirtualDom_node('p');
var $elm$html$Html$pre = _VirtualDom_node('pre');
var $elm$virtual_dom$VirtualDom$text = _VirtualDom_text;
var $elm$html$Html$text = $elm$virtual_dom$VirtualDom$text;
var $author$project$ReportApp$viewFatal = function (error) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('fatal card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$h2,
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text('This report could not be loaded')
					])),
				A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('muted')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('The embedded report data did not match what this viewer expects. Regenerate the report with the same tool version, or open it with --html-ui legacy.')
					])),
				A2(
				$elm$html$Html$pre,
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text(error)
					]))
			]));
};
var $author$project$ReportApp$FileSearch = function (a) {
	return {$: 6, a: a};
};
var $author$project$ReportApp$Filter = function (a) {
	return {$: 4, a: a};
};
var $author$project$ReportApp$ToggleSidebar = {$: 3};
var $author$project$ReportApp$ToggleTheme = {$: 2};
var $author$project$ReportApp$WhatIf = {$: 19};
var $elm$html$Html$button = _VirtualDom_node('button');
var $elm$core$Tuple$second = function (_v0) {
	var y = _v0.b;
	return y;
};
var $elm$html$Html$Attributes$classList = function (classes) {
	return $elm$html$Html$Attributes$class(
		A2(
			$elm$core$String$join,
			' ',
			A2(
				$elm$core$List$map,
				$elm$core$Tuple$first,
				A2($elm$core$List$filter, $elm$core$Tuple$second, classes))));
};
var $author$project$Modern$Stats$Segment = F3(
	function (key, label, value) {
		return {ho: key, hp: label, aW: value};
	});
var $elm$html$Html$a = _VirtualDom_node('a');
var $elm$virtual_dom$VirtualDom$Normal = function (a) {
	return {$: 0, a: a};
};
var $elm$virtual_dom$VirtualDom$on = _VirtualDom_on;
var $elm$html$Html$Events$on = F2(
	function (event, decoder) {
		return A2(
			$elm$virtual_dom$VirtualDom$on,
			event,
			$elm$virtual_dom$VirtualDom$Normal(decoder));
	});
var $elm$html$Html$Events$onClick = function (msg) {
	return A2(
		$elm$html$Html$Events$on,
		'click',
		$elm$json$Json$Decode$succeed(msg));
};
var $author$project$Modern$Ui$action = F2(
	function (label, msg) {
		return A2(
			$elm$html$Html$button,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('linklike'),
					$elm$html$Html$Events$onClick(msg)
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(label)
				]));
	});
var $elm$core$Basics$negate = function (n) {
	return -n;
};
var $elm$core$Basics$abs = function (n) {
	return (n < 0) ? (-n) : n;
};
var $elm$core$String$any = _String_any;
var $elm$core$String$dropRight = F2(
	function (n, string) {
		return (n < 1) ? string : A3($elm$core$String$slice, 0, -n, string);
	});
var $elm$core$String$right = F2(
	function (n, string) {
		return (n < 1) ? '' : A3(
			$elm$core$String$slice,
			-n,
			$elm$core$String$length(string),
			string);
	});
var $author$project$Modern$Format$groupThousands = function (digits) {
	return ($elm$core$String$length(digits) <= 3) ? digits : ($author$project$Modern$Format$groupThousands(
		A2($elm$core$String$dropRight, 3, digits)) + (',' + A2($elm$core$String$right, 3, digits)));
};
var $elm$core$Basics$ge = _Utils_ge;
var $elm$core$String$foldr = _String_foldr;
var $elm$core$String$toList = function (string) {
	return A3($elm$core$String$foldr, $elm$core$List$cons, _List_Nil, string);
};
var $myrho$elm_round$Round$addSign = F2(
	function (signed, str) {
		var isNotZero = A2(
			$elm$core$List$any,
			function (c) {
				return (c !== '0') && (c !== '.');
			},
			$elm$core$String$toList(str));
		return _Utils_ap(
			(signed && isNotZero) ? '-' : '',
			str);
	});
var $elm$core$String$fromFloat = _String_fromNumber;
var $elm$core$String$cons = _String_cons;
var $elm$core$Char$fromCode = _Char_fromCode;
var $myrho$elm_round$Round$increaseNum = function (_v0) {
	var head = _v0.a;
	var tail = _v0.b;
	if (head === '9') {
		var _v1 = $elm$core$String$uncons(tail);
		if (_v1.$ === 1) {
			return '01';
		} else {
			var headtail = _v1.a;
			return A2(
				$elm$core$String$cons,
				'0',
				$myrho$elm_round$Round$increaseNum(headtail));
		}
	} else {
		var c = $elm$core$Char$toCode(head);
		return ((c >= 48) && (c < 57)) ? A2(
			$elm$core$String$cons,
			$elm$core$Char$fromCode(c + 1),
			tail) : '0';
	}
};
var $elm$core$Basics$isInfinite = _Basics_isInfinite;
var $elm$core$Basics$isNaN = _Basics_isNaN;
var $elm$core$String$fromChar = function (_char) {
	return A2($elm$core$String$cons, _char, '');
};
var $elm$core$Bitwise$and = _Bitwise_and;
var $elm$core$Bitwise$shiftRightBy = _Bitwise_shiftRightBy;
var $elm$core$String$repeatHelp = F3(
	function (n, chunk, result) {
		return (n <= 0) ? result : A3(
			$elm$core$String$repeatHelp,
			n >> 1,
			_Utils_ap(chunk, chunk),
			(!(n & 1)) ? result : _Utils_ap(result, chunk));
	});
var $elm$core$String$repeat = F2(
	function (n, chunk) {
		return A3($elm$core$String$repeatHelp, n, chunk, '');
	});
var $elm$core$String$padRight = F3(
	function (n, _char, string) {
		return _Utils_ap(
			string,
			A2(
				$elm$core$String$repeat,
				n - $elm$core$String$length(string),
				$elm$core$String$fromChar(_char)));
	});
var $elm$core$String$reverse = _String_reverse;
var $myrho$elm_round$Round$splitComma = function (str) {
	var _v0 = A2($elm$core$String$split, '.', str);
	if (_v0.b) {
		if (_v0.b.b) {
			var before = _v0.a;
			var _v1 = _v0.b;
			var after = _v1.a;
			return _Utils_Tuple2(before, after);
		} else {
			var before = _v0.a;
			return _Utils_Tuple2(before, '0');
		}
	} else {
		return _Utils_Tuple2('0', '0');
	}
};
var $elm$core$Tuple$mapFirst = F2(
	function (func, _v0) {
		var x = _v0.a;
		var y = _v0.b;
		return _Utils_Tuple2(
			func(x),
			y);
	});
var $myrho$elm_round$Round$toDecimal = function (fl) {
	var _v0 = A2(
		$elm$core$String$split,
		'e',
		$elm$core$String$fromFloat(
			$elm$core$Basics$abs(fl)));
	if (_v0.b) {
		if (_v0.b.b) {
			var num = _v0.a;
			var _v1 = _v0.b;
			var exp = _v1.a;
			var e = A2(
				$elm$core$Maybe$withDefault,
				0,
				$elm$core$String$toInt(
					A2($elm$core$String$startsWith, '+', exp) ? A2($elm$core$String$dropLeft, 1, exp) : exp));
			var _v2 = $myrho$elm_round$Round$splitComma(num);
			var before = _v2.a;
			var after = _v2.b;
			var total = _Utils_ap(before, after);
			var zeroed = (e < 0) ? A2(
				$elm$core$Maybe$withDefault,
				'0',
				A2(
					$elm$core$Maybe$map,
					function (_v3) {
						var a = _v3.a;
						var b = _v3.b;
						return a + ('.' + b);
					},
					A2(
						$elm$core$Maybe$map,
						$elm$core$Tuple$mapFirst($elm$core$String$fromChar),
						$elm$core$String$uncons(
							_Utils_ap(
								A2(
									$elm$core$String$repeat,
									$elm$core$Basics$abs(e),
									'0'),
								total))))) : A3($elm$core$String$padRight, e + 1, '0', total);
			return _Utils_ap(
				(fl < 0) ? '-' : '',
				zeroed);
		} else {
			var num = _v0.a;
			return _Utils_ap(
				(fl < 0) ? '-' : '',
				num);
		}
	} else {
		return '';
	}
};
var $myrho$elm_round$Round$roundFun = F3(
	function (functor, s, fl) {
		if ($elm$core$Basics$isInfinite(fl) || $elm$core$Basics$isNaN(fl)) {
			return $elm$core$String$fromFloat(fl);
		} else {
			var signed = fl < 0;
			var _v0 = $myrho$elm_round$Round$splitComma(
				$myrho$elm_round$Round$toDecimal(
					$elm$core$Basics$abs(fl)));
			var before = _v0.a;
			var after = _v0.b;
			var r = $elm$core$String$length(before) + s;
			var normalized = _Utils_ap(
				A2($elm$core$String$repeat, (-r) + 1, '0'),
				A3(
					$elm$core$String$padRight,
					r,
					'0',
					_Utils_ap(before, after)));
			var totalLen = $elm$core$String$length(normalized);
			var roundDigitIndex = A2($elm$core$Basics$max, 1, r);
			var increase = A2(
				functor,
				signed,
				A3($elm$core$String$slice, roundDigitIndex, totalLen, normalized));
			var remains = A3($elm$core$String$slice, 0, roundDigitIndex, normalized);
			var num = increase ? $elm$core$String$reverse(
				A2(
					$elm$core$Maybe$withDefault,
					'1',
					A2(
						$elm$core$Maybe$map,
						$myrho$elm_round$Round$increaseNum,
						$elm$core$String$uncons(
							$elm$core$String$reverse(remains))))) : remains;
			var numLen = $elm$core$String$length(num);
			var numZeroed = (num === '0') ? num : ((s <= 0) ? _Utils_ap(
				num,
				A2(
					$elm$core$String$repeat,
					$elm$core$Basics$abs(s),
					'0')) : ((_Utils_cmp(
				s,
				$elm$core$String$length(after)) < 0) ? (A3($elm$core$String$slice, 0, numLen - s, num) + ('.' + A3($elm$core$String$slice, numLen - s, numLen, num))) : _Utils_ap(
				before + '.',
				A3($elm$core$String$padRight, s, '0', after))));
			return A2($myrho$elm_round$Round$addSign, signed, numZeroed);
		}
	});
var $myrho$elm_round$Round$round = $myrho$elm_round$Round$roundFun(
	F2(
		function (signed, str) {
			var _v0 = $elm$core$String$uncons(str);
			if (_v0.$ === 1) {
				return false;
			} else {
				if ('5' === _v0.a.a) {
					if (_v0.a.b === '') {
						var _v1 = _v0.a;
						return !signed;
					} else {
						var _v2 = _v0.a;
						return true;
					}
				} else {
					var _v3 = _v0.a;
					var _int = _v3.a;
					return function (i) {
						return ((i > 53) && signed) || ((i >= 53) && (!signed));
					}(
						$elm$core$Char$toCode(_int));
				}
			}
		}));
var $author$project$Modern$Format$decimal = F2(
	function (places, x) {
		var text = A2(
			$myrho$elm_round$Round$round,
			places,
			$elm$core$Basics$abs(x));
		var _v0 = function () {
			var _v1 = A2($elm$core$String$split, '.', text);
			if ((_v1.b && _v1.b.b) && (!_v1.b.b.b)) {
				var w = _v1.a;
				var _v2 = _v1.b;
				var f = _v2.a;
				return _Utils_Tuple2(w, '.' + f);
			} else {
				return _Utils_Tuple2(text, '');
			}
		}();
		var whole = _v0.a;
		var frac = _v0.b;
		var body = _Utils_ap(
			$author$project$Modern$Format$groupThousands(whole),
			frac);
		return ((x < 0) && A2(
			$elm$core$String$any,
			function (c) {
				return (c !== '0') && ((c !== '.') && (c !== ','));
			},
			body)) ? ('−' + body) : body;
	});
var $elm$html$Html$h3 = _VirtualDom_node('h3');
var $elm$html$Html$span = _VirtualDom_node('span');
var $author$project$Modern$Ui$metricBody = F3(
	function (label, value, foot) {
		return _List_fromArray(
			[
				A2(
				$elm$html$Html$span,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('label')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(label)
					])),
				A2(
				$elm$html$Html$span,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('value')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(value)
					])),
				A2(
				$elm$html$Html$span,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('foot')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(foot)
					]))
			]);
	});
var $author$project$Modern$Ui$metric = F4(
	function (label, value, foot, link) {
		if (!link.$) {
			var msg = link.a;
			return A2(
				$elm$html$Html$button,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('card kpi'),
						$elm$html$Html$Events$onClick(msg)
					]),
				A3($author$project$Modern$Ui$metricBody, label, value, foot));
		} else {
			return A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('card kpi')
					]),
				A3($author$project$Modern$Ui$metricBody, label, value, foot));
		}
	});
var $elm$html$Html$section = _VirtualDom_node('section');
var $author$project$Modern$Ui$addedPointsCards = function (split) {
	var pointsCard = F2(
		function (label, points) {
			return A4(
				$author$project$Modern$Ui$metric,
				label,
				A2($author$project$Modern$Format$decimal, 1, points),
				'What-if contribution',
				$elm$core$Maybe$Nothing);
		});
	return A2(
		$elm$html$Html$section,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('added-points-split')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$h3,
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text('Adjusted added points by content')
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('grid added-points-cards')
					]),
				_List_fromArray(
					[
						A2(pointsCard, 'Production added points', split.jQ),
						A2(pointsCard, 'Test added points', split.kp),
						A2(pointsCard, 'Other added points', split.d0)
					])),
				A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('muted')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Other includes comments, documentation and points without content data. The estimates are rounded; traceability is separate.')
					]))
			]));
};
var $author$project$Modern$Data$addedPointsTotal = function (split) {
	return (split.jQ + split.kp) + split.d0;
};
var $author$project$Modern$Data$breakdownOf = function (pr) {
	return A2(
		$elm$core$Maybe$andThen,
		function ($) {
			return $.cG;
		},
		pr.cu);
};
var $author$project$Modern$Ui$card = F4(
	function (width, title, description, body) {
		return A2(
			$elm$html$Html$section,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					'card span-' + $elm$core$String$fromInt(width))
				]),
			A2(
				$elm$core$List$cons,
				A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('card-head')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_Nil,
							_List_fromArray(
								[
									A2(
									$elm$html$Html$h3,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text(title)
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('desc')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(description)
										]))
								]))
						])),
				body));
	});
var $elm$core$String$endsWith = _String_endsWith;
var $author$project$Modern$Format$dropZeroDecimal = function (s) {
	return A2($elm$core$String$endsWith, '.0', s) ? A2($elm$core$String$dropRight, 2, s) : s;
};
var $elm$core$Basics$round = _Basics_round;
var $author$project$Modern$Format$pct = function (share) {
	var p = share * 100;
	return ((p > 0) && (p < 10)) ? ($author$project$Modern$Format$dropZeroDecimal(
		A2($myrho$elm_round$Round$round, 1, p)) + '%') : ($elm$core$String$fromInt(
		$elm$core$Basics$round(p)) + '%');
};
var $elm$virtual_dom$VirtualDom$style = _VirtualDom_style;
var $elm$html$Html$Attributes$style = $elm$virtual_dom$VirtualDom$style;
var $elm$core$List$sum = function (numbers) {
	return A3($elm$core$List$foldl, $elm$core$Basics$add, 0, numbers);
};
var $elm$html$Html$Attributes$title = $elm$html$Html$Attributes$stringProperty('title');
var $author$project$Modern$Chart$composition = F2(
	function (prefix, segments) {
		var nonzero = A2(
			$elm$core$List$filter,
			function (s) {
				return s.aW > 0;
			},
			segments);
		var total = $elm$core$List$sum(
			A2(
				$elm$core$List$map,
				function ($) {
					return $.aW;
				},
				nonzero));
		var label = function (s) {
			return s.hp + (' · ' + ($author$project$Modern$Format$pct(s.aW / total) + (' (' + (A2($author$project$Modern$Format$decimal, 1, s.aW) + ')'))));
		};
		var color = function (s) {
			return 'var(--' + (prefix + ('-' + (s.ho + ')')));
		};
		return (total <= 0) ? A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('muted')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text('No values to chart.')
				])) : A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('stack'),
							A2($elm$html$Html$Attributes$attribute, 'aria-hidden', 'true')
						]),
					A2(
						$elm$core$List$map,
						function (s) {
							return A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$title(
										label(s)),
										A2(
										$elm$html$Html$Attributes$style,
										'flex',
										$elm$core$String$fromFloat(s.aW)),
										A2(
										$elm$html$Html$Attributes$style,
										'background',
										color(s))
									]),
								_List_Nil);
						},
						nonzero)),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('legend')
						]),
					A2(
						$elm$core$List$map,
						function (s) {
							return A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$title(
										label(s))
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$span,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('swatch'),
												A2(
												$elm$html$Html$Attributes$style,
												'background',
												color(s))
											]),
										_List_Nil),
										$elm$html$Html$text(
										s.hp + (' ' + $author$project$Modern$Format$pct(s.aW / total)))
									]));
						},
						nonzero))
				]));
	});
var $elm$core$List$drop = F2(
	function (n, list) {
		drop:
		while (true) {
			if (n <= 0) {
				return list;
			} else {
				if (!list.b) {
					return list;
				} else {
					var x = list.a;
					var xs = list.b;
					var $temp$n = n - 1,
						$temp$list = xs;
					n = $temp$n;
					list = $temp$list;
					continue drop;
				}
			}
		}
	});
var $author$project$Modern$Format$monthNames = _List_fromArray(
	['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']);
var $author$project$Modern$Format$monthShort = function (ym) {
	return A2(
		$elm$core$Maybe$withDefault,
		ym,
		A2(
			$elm$core$Maybe$andThen,
			function (m) {
				return $elm$core$List$head(
					A2($elm$core$List$drop, m - 1, $author$project$Modern$Format$monthNames));
			},
			$elm$core$String$toInt(
				A3($elm$core$String$slice, 5, 7, ym))));
};
var $author$project$Modern$Format$monthLong = function (ym) {
	return $author$project$Modern$Format$monthShort(ym) + (' ' + A2($elm$core$String$left, 4, ym));
};
var $author$project$Modern$Format$date = function (iso) {
	var _v0 = $elm$core$String$toInt(
		A3($elm$core$String$slice, 8, 10, iso));
	if (!_v0.$) {
		var d = _v0.a;
		return $elm$core$String$fromInt(d) + (' ' + $author$project$Modern$Format$monthLong(iso));
	} else {
		return $elm$core$String$isEmpty(iso) ? '—' : iso;
	}
};
var $elm$html$Html$Attributes$href = function (url) {
	return A2(
		$elm$html$Html$Attributes$stringProperty,
		'href',
		_VirtualDom_noJavaScriptUri(url));
};
var $author$project$Modern$Format$int = function (n) {
	var digits = $elm$core$String$fromInt(
		$elm$core$Basics$abs(n));
	var grouped = $author$project$Modern$Format$groupThousands(digits);
	return (n < 0) ? ('−' + grouped) : grouped;
};
var $elm$core$List$isEmpty = function (xs) {
	if (!xs.b) {
		return true;
	} else {
		return false;
	}
};
var $author$project$Modern$Ui$kpis = $elm$html$Html$div(
	_List_fromArray(
		[
			$elm$html$Html$Attributes$class('grid kpis')
		]));
var $elm$html$Html$Attributes$scope = $elm$html$Html$Attributes$stringProperty('scope');
var $elm$html$Html$table = _VirtualDom_node('table');
var $elm$html$Html$tbody = _VirtualDom_node('tbody');
var $elm$html$Html$td = _VirtualDom_node('td');
var $elm$html$Html$th = _VirtualDom_node('th');
var $elm$html$Html$thead = _VirtualDom_node('thead');
var $elm$html$Html$tr = _VirtualDom_node('tr');
var $author$project$Modern$Ui$listTable = F2(
	function (labels, rows) {
		return $elm$core$List$isEmpty(rows) ? A2(
			$elm$html$Html$p,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('empty')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text('No matching entries.')
				])) : A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('table-wrap')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$table,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('data')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$thead,
							_List_Nil,
							_List_fromArray(
								[
									A2(
									$elm$html$Html$tr,
									_List_Nil,
									A2(
										$elm$core$List$map,
										function (l) {
											return A2(
												$elm$html$Html$th,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$scope('col')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(l)
													]));
										},
										labels))
								])),
							A2(
							$elm$html$Html$tbody,
							_List_Nil,
							A2(
								$elm$core$List$map,
								function (cells) {
									return A2(
										$elm$html$Html$tr,
										_List_Nil,
										A2(
											$elm$core$List$map,
											function (c) {
												return A2(
													$elm$html$Html$td,
													_List_Nil,
													_List_fromArray(
														[c]));
											},
											cells));
								},
								rows))
						]))
				]));
	});
var $author$project$Modern$Stats$sumBy = function (f) {
	return A2(
		$elm$core$List$foldl,
		F2(
			function (x, acc) {
				return acc + f(x);
			}),
		0);
};
var $author$project$Modern$Stats$noveltySegments = function (prs) {
	var total = function (f) {
		return A2(
			$author$project$Modern$Stats$sumBy,
			A2(
				$elm$core$Basics$composeR,
				$author$project$Modern$Data$breakdownOf,
				A2(
					$elm$core$Basics$composeR,
					$elm$core$Maybe$map(f),
					$elm$core$Maybe$withDefault(0))),
			prs);
	};
	return _List_fromArray(
		[
			A3(
			$author$project$Modern$Stats$Segment,
			'formatting',
			'Formatting',
			total(
				function ($) {
					return $.gQ;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'low',
			'Low',
			total(
				function ($) {
					return $.hR;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'medium_low',
			'Medium-low',
			total(
				function ($) {
					return $.iv;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'medium_high',
			'Medium-high',
			total(
				function ($) {
					return $.ib;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'high',
			'High',
			total(
				function ($) {
					return $.ha;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'move',
			'Move',
			total(
				function ($) {
					return $.iY;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'copy',
			'Copy',
			total(
				function ($) {
					return $.f5;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'new',
			'New',
			total(
				function ($) {
					return $.jo;
				}))
		]);
};
var $author$project$Modern$Stats$points = function (pr) {
	var _v0 = $author$project$Modern$Data$breakdownOf(pr);
	if (!_v0.$) {
		var b = _v0.a;
		return $elm$core$Maybe$Just(b.e9);
	} else {
		return A2(
			$elm$core$Maybe$andThen,
			function ($) {
				return $.jK;
			},
			pr.cu);
	}
};
var $author$project$Modern$Data$prStateLabel = function (state) {
	switch (state) {
		case 0:
			return 'merged';
		case 1:
			return 'closed';
		default:
			return 'open';
	}
};
var $elm$html$Html$Attributes$rel = _VirtualDom_attribute('rel');
var $elm$html$Html$Attributes$id = $elm$html$Html$Attributes$stringProperty('id');
var $elm$html$Html$input = _VirtualDom_node('input');
var $elm$html$Html$Events$alwaysStop = function (x) {
	return _Utils_Tuple2(x, true);
};
var $elm$virtual_dom$VirtualDom$MayStopPropagation = function (a) {
	return {$: 1, a: a};
};
var $elm$html$Html$Events$stopPropagationOn = F2(
	function (event, decoder) {
		return A2(
			$elm$virtual_dom$VirtualDom$on,
			event,
			$elm$virtual_dom$VirtualDom$MayStopPropagation(decoder));
	});
var $elm$html$Html$Events$targetValue = A2(
	$elm$json$Json$Decode$at,
	_List_fromArray(
		['target', 'value']),
	$elm$json$Json$Decode$string);
var $elm$html$Html$Events$onInput = function (tagger) {
	return A2(
		$elm$html$Html$Events$stopPropagationOn,
		'input',
		A2(
			$elm$json$Json$Decode$map,
			$elm$html$Html$Events$alwaysStop,
			A2($elm$json$Json$Decode$map, tagger, $elm$html$Html$Events$targetValue)));
};
var $elm$html$Html$Attributes$placeholder = $elm$html$Html$Attributes$stringProperty('placeholder');
var $elm$html$Html$Attributes$type_ = $elm$html$Html$Attributes$stringProperty('type');
var $elm$html$Html$Attributes$value = $elm$html$Html$Attributes$stringProperty('value');
var $author$project$Modern$Ui$searchField = F4(
	function (id, label, value, change) {
		return A2(
			$elm$html$Html$input,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$id(id),
					$elm$html$Html$Attributes$class('search'),
					$elm$html$Html$Attributes$type_('search'),
					$elm$html$Html$Attributes$placeholder(label),
					A2($elm$html$Html$Attributes$attribute, 'aria-label', label),
					$elm$html$Html$Attributes$value(value),
					$elm$html$Html$Events$onInput(change)
				]),
			_List_Nil);
	});
var $elm$core$List$sortBy = _List_sortBy;
var $elm$html$Html$Attributes$target = $elm$html$Html$Attributes$stringProperty('target');
var $elm$core$String$toLower = _String_toLower;
var $author$project$Modern$PullRequests$drawer = F4(
	function (pr, search, change, openFile) {
		return _List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('meta')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class(
								'pill ' + $author$project$Modern$Data$prStateLabel(pr.kh))
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								$author$project$Modern$Data$prStateLabel(pr.kh))
							])),
						$elm$html$Html$text(
						A2(
							$elm$core$String$join,
							' · ',
							_List_fromArray(
								[
									pr.eg + (' #' + $elm$core$String$fromInt(pr.bP)),
									pr.kT,
									'Opened ' + $author$project$Modern$Format$date(pr.f9)
								]))),
						A2(
						$elm$core$Maybe$withDefault,
						$elm$html$Html$text(''),
						A2(
							$elm$core$Maybe$map,
							function (d) {
								return $elm$html$Html$text(
									'Completed ' + $author$project$Modern$Format$date(d));
							},
							pr.a0)),
						A2(
						$elm$core$Maybe$withDefault,
						$elm$html$Html$text(''),
						A2(
							$elm$core$Maybe$map,
							function (url) {
								return A2(
									$elm$html$Html$a,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$href(url),
											$elm$html$Html$Attributes$target('_blank'),
											$elm$html$Html$Attributes$rel('noopener noreferrer')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Open original PR ↗')
										]));
							},
							A2(
								$elm$core$Maybe$andThen,
								function (url) {
									return (A2($elm$core$String$startsWith, 'https://', url) || A2($elm$core$String$startsWith, 'http://', url)) ? $elm$core$Maybe$Just(url) : $elm$core$Maybe$Nothing;
								},
								pr.eU)))
					])),
				$author$project$Modern$Ui$kpis(
				_Utils_ap(
					_List_fromArray(
						[
							A4(
							$author$project$Modern$Ui$metric,
							'Lines added',
							$author$project$Modern$Format$int(pr.cx),
							'This PR',
							$elm$core$Maybe$Nothing),
							A4(
							$author$project$Modern$Ui$metric,
							'Lines removed',
							$author$project$Modern$Format$int(pr.ee),
							'This PR',
							$elm$core$Maybe$Nothing),
							A4(
							$author$project$Modern$Ui$metric,
							'Added points',
							A2(
								$elm$core$Maybe$withDefault,
								'—',
								A2(
									$elm$core$Maybe$map,
									$author$project$Modern$Format$decimal(1),
									$author$project$Modern$Stats$points(pr))),
							'Novelty buckets',
							$elm$core$Maybe$Nothing)
						]),
					function () {
						var _v0 = pr.cy;
						if (!_v0.$) {
							var split = _v0.a;
							return _List_fromArray(
								[
									A4(
									$author$project$Modern$Ui$metric,
									'Adjusted added points',
									A2(
										$author$project$Modern$Format$decimal,
										1,
										$author$project$Modern$Data$addedPointsTotal(split)),
									'What-if total',
									$elm$core$Maybe$Nothing)
								]);
						} else {
							return _List_Nil;
						}
					}())),
				_Utils_eq(
				A2(
					$elm$core$Maybe$map,
					function ($) {
						return $.eA;
					},
					pr.cu),
				$elm$core$Maybe$Just('partial')) ? A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('banner')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Partial diff: these points may understate the change.')
					])) : $elm$html$Html$text(''),
				(!_Utils_eq(
				$author$project$Modern$Data$breakdownOf(pr),
				$elm$core$Maybe$Nothing)) ? A2(
				$author$project$Modern$Chart$composition,
				'nv',
				$author$project$Modern$Stats$noveltySegments(
					_List_fromArray(
						[pr]))) : $elm$html$Html$text(''),
				A2(
				$elm$core$Maybe$withDefault,
				$elm$html$Html$text(''),
				A2($elm$core$Maybe$map, $author$project$Modern$Ui$addedPointsCards, pr.cy)),
				function () {
				var _v1 = pr.dA;
				if (!_v1.$) {
					var totals = _v1.a;
					return A4(
						$author$project$Modern$Ui$card,
						12,
						'Added lines by file type',
						'Raw lines, before scoring',
						_List_fromArray(
							[
								A2(
								$author$project$Modern$Chart$composition,
								'ct',
								_List_fromArray(
									[
										A3($author$project$Modern$Stats$Segment, 'production', 'Production', totals.jR),
										A3($author$project$Modern$Stats$Segment, 'test', 'Test', totals.kq)
									]))
							]));
				} else {
					return $elm$html$Html$text('');
				}
			}(),
				A2(
				$elm$html$Html$section,
				_List_Nil,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h3,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(
								'Files · ' + $elm$core$String$fromInt(
									$elm$core$List$length(pr.aB)))
							])),
						function () {
						if ($elm$core$List$isEmpty(pr.aB)) {
							return $elm$html$Html$text('No file rows supplied. Generate with --file-details for file-level changes.');
						} else {
							var files = A2(
								$elm$core$List$sortBy,
								function (f) {
									return -(f.cx + f.ee);
								},
								A2(
									$elm$core$List$filter,
									function (f) {
										return A2(
											$elm$core$String$contains,
											$elm$core$String$toLower(search),
											$elm$core$String$toLower(f.jI));
									},
									pr.aB));
							return A2(
								$elm$html$Html$div,
								_List_Nil,
								_List_fromArray(
									[
										A4($author$project$Modern$Ui$searchField, 'drawer-search', 'Filter file paths', search, change),
										A2(
										$author$project$Modern$Ui$listTable,
										_List_fromArray(
											['Path', 'Status', 'Added', 'Removed']),
										A2(
											$elm$core$List$map,
											function (f) {
												return _List_fromArray(
													[
														A2(
														$author$project$Modern$Ui$action,
														f.jI,
														openFile(f.jI)),
														$elm$html$Html$text(f.eA),
														$elm$html$Html$text(
														$author$project$Modern$Format$int(f.cx)),
														$elm$html$Html$text(
														$author$project$Modern$Format$int(f.ee))
													]);
											},
											files))
									]));
						}
					}()
					]))
			]);
	});
var $elm$html$Html$aside = _VirtualDom_node('aside');
var $author$project$ReportApp$panelContents = F2(
	function (title, content) {
		return _List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('panel-head')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$id('panel-title')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(title)
							])),
						A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$id('close-drawer'),
								$elm$html$Html$Attributes$class('btn'),
								$elm$html$Html$Events$onClick($author$project$ReportApp$Close)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Close')
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('panel-body')
					]),
				content)
			]);
	});
var $author$project$ReportApp$drawerView = F2(
	function (title, content) {
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('scrim'),
							$elm$html$Html$Events$onClick($author$project$ReportApp$Close)
						]),
					_List_Nil),
					A2(
					$elm$html$Html$aside,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('drawer'),
							A2($elm$html$Html$Attributes$attribute, 'role', 'dialog'),
							A2($elm$html$Html$Attributes$attribute, 'aria-modal', 'true'),
							A2($elm$html$Html$Attributes$attribute, 'aria-labelledby', 'panel-title')
						]),
					A2($author$project$ReportApp$panelContents, title, content))
				]));
	});
var $elm$html$Html$main_ = _VirtualDom_node('main');
var $author$project$Modern$Route$ChurnSection = 5;
var $author$project$Modern$Route$Glossary = {$: 7};
var $author$project$Modern$Route$GlossarySection = 6;
var $author$project$Modern$Shell$Navigate = function (a) {
	return {$: 0, a: a};
};
var $author$project$ReportApp$Navigate = function (a) {
	return {$: 0, a: a};
};
var $author$project$Modern$Icon$Icon = $elm$core$Basics$identity;
var $elm$svg$Svg$Attributes$d = _VirtualDom_attribute('d');
var $elm$svg$Svg$trustedNode = _VirtualDom_nodeNS('http://www.w3.org/2000/svg');
var $elm$svg$Svg$path = $elm$svg$Svg$trustedNode('path');
var $author$project$Modern$Icon$paths = function (ds) {
	return A2(
		$elm$core$List$map,
		function (d) {
			return A2(
				$elm$svg$Svg$path,
				_List_fromArray(
					[
						$elm$svg$Svg$Attributes$d(d)
					]),
				_List_Nil);
		},
		ds);
};
var $author$project$Modern$Icon$book = $author$project$Modern$Icon$paths(
	_List_fromArray(
		['M4 19.5A2.5 2.5 0 0 1 6.5 17H20V3H6.5A2.5 2.5 0 0 0 4 5.5z', 'M4 19.5V21h16']));
var $author$project$Modern$Route$Churn = {$: 6};
var $author$project$Modern$Route$Effort = {$: 5};
var $author$project$Modern$Route$EffortSection = 4;
var $author$project$Modern$Route$MergedTab = 0;
var $author$project$Modern$Route$Modules = {$: 3};
var $author$project$Modern$Route$ModulesSection = 2;
var $author$project$Modern$Route$OverviewSection = 0;
var $author$project$Modern$Route$PeopleSection = 1;
var $author$project$Modern$Route$PullRequestsSection = 3;
var $author$project$Modern$Icon$activity = $author$project$Modern$Icon$paths(
	_List_fromArray(
		['M22 12h-4l-3 9L9 3l-3 9H2']));
var $author$project$Modern$Icon$box = $author$project$Modern$Icon$paths(
	_List_fromArray(
		['M21 8 12 3 3 8v8l9 5 9-5z', 'm3 8 9 5 9-5', 'M12 13v8']));
var $elm$svg$Svg$Attributes$height = _VirtualDom_attribute('height');
var $elm$svg$Svg$rect = $elm$svg$Svg$trustedNode('rect');
var $elm$svg$Svg$Attributes$rx = _VirtualDom_attribute('rx');
var $elm$svg$Svg$Attributes$width = _VirtualDom_attribute('width');
var $elm$svg$Svg$Attributes$x = _VirtualDom_attribute('x');
var $elm$svg$Svg$Attributes$y = _VirtualDom_attribute('y');
var $author$project$Modern$Icon$dashboard = _List_fromArray(
	[
		A2(
		$elm$svg$Svg$rect,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$x('3'),
				$elm$svg$Svg$Attributes$y('3'),
				$elm$svg$Svg$Attributes$width('7'),
				$elm$svg$Svg$Attributes$height('9'),
				$elm$svg$Svg$Attributes$rx('1')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$rect,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$x('14'),
				$elm$svg$Svg$Attributes$y('3'),
				$elm$svg$Svg$Attributes$width('7'),
				$elm$svg$Svg$Attributes$height('5'),
				$elm$svg$Svg$Attributes$rx('1')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$rect,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$x('14'),
				$elm$svg$Svg$Attributes$y('12'),
				$elm$svg$Svg$Attributes$width('7'),
				$elm$svg$Svg$Attributes$height('9'),
				$elm$svg$Svg$Attributes$rx('1')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$rect,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$x('3'),
				$elm$svg$Svg$Attributes$y('16'),
				$elm$svg$Svg$Attributes$width('7'),
				$elm$svg$Svg$Attributes$height('5'),
				$elm$svg$Svg$Attributes$rx('1')
			]),
		_List_Nil)
	]);
var $author$project$Modern$Icon$file = $author$project$Modern$Icon$paths(
	_List_fromArray(
		['M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z', 'M14 2v6h6', 'M9 15h6', 'M9 18h4']));
var $author$project$Modern$Route$PullRequests = function (a) {
	return {$: 4, a: a};
};
var $author$project$Modern$Route$prs = function (tab) {
	return $author$project$Modern$Route$PullRequests(
		{iF: $elm$core$Maybe$Nothing, cp: tab, kT: $elm$core$Maybe$Nothing});
};
var $elm$svg$Svg$circle = $elm$svg$Svg$trustedNode('circle');
var $elm$svg$Svg$Attributes$cx = _VirtualDom_attribute('cx');
var $elm$svg$Svg$Attributes$cy = _VirtualDom_attribute('cy');
var $elm$svg$Svg$Attributes$r = _VirtualDom_attribute('r');
var $author$project$Modern$Icon$pullRequest = _List_fromArray(
	[
		A2(
		$elm$svg$Svg$circle,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$cx('18'),
				$elm$svg$Svg$Attributes$cy('18'),
				$elm$svg$Svg$Attributes$r('3')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$circle,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$cx('6'),
				$elm$svg$Svg$Attributes$cy('6'),
				$elm$svg$Svg$Attributes$r('3')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$path,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$d('M13 6h3a2 2 0 0 1 2 2v7')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$path,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$d('M6 9v12')
			]),
		_List_Nil)
	]);
var $author$project$Modern$Icon$users = _List_fromArray(
	[
		A2(
		$elm$svg$Svg$path,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$d('M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$circle,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$cx('9'),
				$elm$svg$Svg$Attributes$cy('7'),
				$elm$svg$Svg$Attributes$r('4')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$path,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$d('M22 21v-2a4 4 0 0 0-3-3.87')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$path,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$d('M16 3.13a4 4 0 0 1 0 7.75')
			]),
		_List_Nil)
	]);
var $author$project$ReportApp$navEntries = _List_fromArray(
	[
		_Utils_Tuple3(0, $author$project$Modern$Route$Overview, $author$project$Modern$Icon$dashboard),
		_Utils_Tuple3(1, $author$project$Modern$Route$People, $author$project$Modern$Icon$users),
		_Utils_Tuple3(2, $author$project$Modern$Route$Modules, $author$project$Modern$Icon$box),
		_Utils_Tuple3(
		3,
		$author$project$Modern$Route$prs(0),
		$author$project$Modern$Icon$pullRequest),
		_Utils_Tuple3(4, $author$project$Modern$Route$Effort, $author$project$Modern$Icon$activity),
		_Utils_Tuple3(5, $author$project$Modern$Route$Churn, $author$project$Modern$Icon$file)
	]);
var $author$project$Modern$Route$section = function (route) {
	switch (route.$) {
		case 0:
			return 0;
		case 1:
			return 1;
		case 2:
			return 1;
		case 3:
			return 2;
		case 4:
			return 3;
		case 5:
			return 4;
		case 6:
			return 5;
		default:
			return 6;
	}
};
var $author$project$Modern$Route$sectionTitle = function (s) {
	switch (s) {
		case 0:
			return 'Overview';
		case 1:
			return 'People';
		case 2:
			return 'Modules';
		case 3:
			return 'Pull requests';
		case 4:
			return 'Effort';
		case 5:
			return 'High-churn files';
		default:
			return 'Glossary';
	}
};
var $author$project$ReportApp$navGroups = F2(
	function (route, report) {
		var current = $author$project$Modern$Route$section(route);
		var item = function (_v1) {
			var section = _v1.a;
			var destination = _v1.b;
			var icon = _v1.c;
			return {
				c2: _Utils_eq(section, current),
				dq: icon,
				hp: $author$project$Modern$Route$sectionTitle(section),
				eG: $author$project$Modern$Shell$Navigate(
					$author$project$ReportApp$Navigate(destination))
			};
		};
		return _List_fromArray(
			[
				_Utils_Tuple2(
				'Report',
				A2(
					$elm$core$List$map,
					item,
					A2(
						$elm$core$List$filter,
						function (_v0) {
							var s = _v0.a;
							return (s !== 5) || (!$elm$core$List$isEmpty(report.fE));
						},
						$author$project$ReportApp$navEntries))),
				_Utils_Tuple2(
				'Reference',
				_List_fromArray(
					[
						item(
						_Utils_Tuple3(6, $author$project$Modern$Route$Glossary, $author$project$Modern$Icon$book))
					]))
			]);
	});
var $elm$html$Html$Attributes$tabindex = function (n) {
	return A2(
		_VirtualDom_attribute,
		'tabIndex',
		$elm$core$String$fromInt(n));
};
var $author$project$Modern$FileEvidence$rangeRow = function (range) {
	var lines = ((range.aT <= 0) || (_Utils_cmp(range.bl, range.aT) < 0)) ? 'Not recorded' : (_Utils_eq(range.aT, range.bl) ? $author$project$Modern$Format$int(range.aT) : ($author$project$Modern$Format$int(range.aT) + ('–' + $author$project$Modern$Format$int(range.bl))));
	var bucket = function () {
		var _v0 = range.fp;
		switch (_v0) {
			case 'MediumLow':
				return 'Medium-low';
			case 'MediumHigh':
				return 'Medium-high';
			default:
				var other = _v0;
				return other;
		}
	}();
	return A2(
		$elm$core$List$map,
		$elm$html$Html$text,
		_List_fromArray(
			[
				lines,
				bucket,
				A2($author$project$Modern$Format$decimal, 3, range.ew),
				A2($author$project$Modern$Format$decimal, 3, range.e_),
				A2($author$project$Modern$Format$decimal, 3, range.cN),
				A2($author$project$Modern$Format$decimal, 3, range.d3)
			]));
};
var $elm$html$Html$strong = _VirtualDom_node('strong');
var $author$project$Modern$FileEvidence$view = F3(
	function (evidence, pr, path) {
		if (evidence.$ === 1) {
			return A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('muted')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('This report doesn\'t include scoring ranges. Generate a modern HTML report with --weighted-loc and --file-details to view them.')
					]));
		} else {
			var index = evidence.a;
			var _v1 = A2(
				$elm$core$Maybe$andThen,
				$elm$core$Dict$get(path),
				A2($elm$core$Dict$get, pr, index));
			if (!_v1.$) {
				var ranges = _v1.a;
				return A2(
					$elm$html$Html$div,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$p,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('Scanned Added Points by range. Line numbers usually refer to the new side of the scored diff; rename evidence can summarize reused content across a whole file. Points apply to the range as a whole. Overlapping entries can represent separate contributions.')
								])),
							A2(
							$elm$html$Html$p,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('muted')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('These values use the original scan weights, not What-if settings. Regenerate with --embed-source for live line previews when diff text is available. Removed points and traceability are not shown here.')
								])),
							A2(
							$author$project$Modern$Ui$listTable,
							_List_fromArray(
								['Lines', 'Bucket', 'Size units', 'Weight', 'Complexity', 'Added points']),
							A2($elm$core$List$map, $author$project$Modern$FileEvidence$rangeRow, ranges)),
							A2(
							$elm$html$Html$p,
							_List_Nil,
							_List_fromArray(
								[
									A2(
									$elm$html$Html$strong,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text('Recorded range subtotal: ')
										])),
									$elm$html$Html$text(
									A2(
										$author$project$Modern$Format$decimal,
										3,
										$elm$core$List$sum(
											A2(
												$elm$core$List$map,
												function ($) {
													return $.d3;
												},
												ranges))))
								]))
						]));
			} else {
				return A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('muted')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('No added-point ranges were recorded for this file. This does not imply a zero score: the report may have incomplete diffs or no weighted scan for this PR, and removal-only changes have no added range.')
						]));
			}
		}
	});
var $elm$html$Html$label = _VirtualDom_node('label');
var $elm$html$Html$option = _VirtualDom_node('option');
var $elm$html$Html$select = _VirtualDom_node('select');
var $elm$json$Json$Encode$bool = _Json_wrap;
var $elm$html$Html$Attributes$boolProperty = F2(
	function (key, bool) {
		return A2(
			_VirtualDom_property,
			key,
			$elm$json$Json$Encode$bool(bool));
	});
var $elm$html$Html$Attributes$selected = $elm$html$Html$Attributes$boolProperty('selected');
var $elm$core$Dict$singleton = F2(
	function (key, value) {
		return A5($elm$core$Dict$RBNode_elm_builtin, 1, key, value, $elm$core$Dict$RBEmpty_elm_builtin, $elm$core$Dict$RBEmpty_elm_builtin);
	});
var $elm$core$Set$singleton = function (key) {
	return A2($elm$core$Dict$singleton, key, 0);
};
var $author$project$Modern$Filters$view = F3(
	function (change, filters, report) {
		var picker = F4(
			function (label, current, choices, select) {
				return A2(
					$elm$html$Html$label,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('chip')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(label),
							A2(
							$elm$html$Html$select,
							_List_fromArray(
								[
									$elm$html$Html$Events$onInput(select)
								]),
							A2(
								$elm$core$List$map,
								function (_v0) {
									var key = _v0.a;
									var name = _v0.b;
									return A2(
										$elm$html$Html$option,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$value(key),
												$elm$html$Html$Attributes$selected(
												_Utils_eq(key, current))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(name)
											]));
								},
								choices))
						]));
			});
		var periods = A2(
			$elm$core$List$map,
			function (m) {
				return _Utils_Tuple2(
					m,
					$author$project$Modern$Format$monthLong(m));
			},
			report.b1);
		var all = $author$project$Modern$Stats$allFilters(report);
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('filters')
				]),
			_List_fromArray(
				[
					A4(
					picker,
					'Person',
					_Utils_eq(filters.eV, all.eV) ? '' : A2(
						$elm$core$Maybe$withDefault,
						'',
						$elm$core$List$head(
							$elm$core$Set$toList(filters.eV))),
					A2(
						$elm$core$List$cons,
						_Utils_Tuple2('', 'Everyone'),
						A2(
							$elm$core$List$map,
							function (u) {
								return _Utils_Tuple2(u, u);
							},
							report.eV)),
					function (u) {
						return change(
							_Utils_update(
								filters,
								{
									eV: (u === '') ? all.eV : $elm$core$Set$singleton(u)
								}));
					}),
					A4(
					picker,
					'From',
					filters.bo,
					periods,
					function (m) {
						return change(
							_Utils_update(
								filters,
								{
									bo: m,
									bD: A2($elm$core$Basics$max, m, filters.bD)
								}));
					}),
					A4(
					picker,
					'To',
					filters.bD,
					periods,
					function (m) {
						return change(
							_Utils_update(
								filters,
								{
									bo: A2($elm$core$Basics$min, m, filters.bo),
									bD: m
								}));
					}),
					(!_Utils_eq(filters, all)) ? A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('chip'),
							$elm$html$Html$Events$onClick(
							change(all))
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Clear filters')
						])) : $elm$html$Html$text('')
				]));
	});
var $elm$html$Html$h1 = _VirtualDom_node('h1');
var $elm$html$Html$header = _VirtualDom_node('header');
var $elm$html$Html$nav = _VirtualDom_node('nav');
var $elm$svg$Svg$Attributes$fill = _VirtualDom_attribute('fill');
var $elm$virtual_dom$VirtualDom$map = _VirtualDom_map;
var $elm$html$Html$map = $elm$virtual_dom$VirtualDom$map;
var $elm$svg$Svg$Attributes$stroke = _VirtualDom_attribute('stroke');
var $elm$svg$Svg$Attributes$strokeLinecap = _VirtualDom_attribute('stroke-linecap');
var $elm$svg$Svg$Attributes$strokeLinejoin = _VirtualDom_attribute('stroke-linejoin');
var $elm$svg$Svg$Attributes$strokeWidth = _VirtualDom_attribute('stroke-width');
var $elm$svg$Svg$svg = $elm$svg$Svg$trustedNode('svg');
var $elm$svg$Svg$Attributes$viewBox = _VirtualDom_attribute('viewBox');
var $author$project$Modern$Icon$render = F2(
	function (extra, _v0) {
		var children = _v0;
		return A2(
			$elm$html$Html$map,
			$elm$core$Basics$never,
			A2(
				$elm$svg$Svg$svg,
				_Utils_ap(
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$viewBox('0 0 24 24'),
							$elm$svg$Svg$Attributes$fill('none'),
							$elm$svg$Svg$Attributes$stroke('currentColor'),
							$elm$svg$Svg$Attributes$strokeWidth('2'),
							$elm$svg$Svg$Attributes$strokeLinecap('round'),
							$elm$svg$Svg$Attributes$strokeLinejoin('round')
						]),
					extra),
				children));
	});
var $author$project$Modern$Icon$view = function (icon) {
	return A2($author$project$Modern$Icon$render, _List_Nil, icon);
};
var $author$project$Modern$Shell$navItem = function (item) {
	var contents = _List_fromArray(
		[
			$author$project$Modern$Icon$view(item.dq),
			A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('nav-label')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(item.hp)
				]))
		]);
	var attrs = _Utils_ap(
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('nav-item'),
				$elm$html$Html$Attributes$title(item.hp),
				A2($elm$html$Html$Attributes$attribute, 'aria-label', item.hp)
			]),
		item.c2 ? _List_fromArray(
			[
				A2($elm$html$Html$Attributes$attribute, 'aria-current', 'page')
			]) : _List_Nil);
	var _v0 = item.eG;
	if (!_v0.$) {
		var msg = _v0.a;
		return A2(
			$elm$html$Html$button,
			A2(
				$elm$core$List$cons,
				$elm$html$Html$Attributes$type_('button'),
				A2(
					$elm$core$List$cons,
					$elm$html$Html$Events$onClick(msg),
					attrs)),
			contents);
	} else {
		var href = _v0.a;
		return A2(
			$elm$html$Html$a,
			A2(
				$elm$core$List$cons,
				$elm$html$Html$Attributes$href(href),
				attrs),
			contents);
	}
};
var $author$project$Modern$Icon$panel = _List_fromArray(
	[
		A2(
		$elm$svg$Svg$rect,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$x('3'),
				$elm$svg$Svg$Attributes$y('3'),
				$elm$svg$Svg$Attributes$width('18'),
				$elm$svg$Svg$Attributes$height('18'),
				$elm$svg$Svg$Attributes$rx('2')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$path,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$d('M9 3v18')
			]),
		_List_Nil)
	]);
var $author$project$Modern$Shell$sidebar = function (config) {
	var toggleLabel = config.bG ? 'Expand sidebar' : 'Collapse sidebar';
	return A2(
		$elm$html$Html$nav,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('sidebar'),
				A2($elm$html$Html$Attributes$attribute, 'aria-label', config.dQ)
			]),
		_Utils_ap(
			A2(
				$elm$core$List$concatMap,
				function (_v0) {
					var label = _v0.a;
					var items = _v0.b;
					return A2(
						$elm$core$List$cons,
						A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('nav-section')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(label)
								])),
						A2($elm$core$List$map, $author$project$Modern$Shell$navItem, items));
				},
				config.dj),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('spacer')
						]),
					_List_Nil),
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$type_('button'),
							$elm$html$Html$Attributes$class('nav-item sidebar-toggle'),
							$elm$html$Html$Attributes$title(toggleLabel),
							A2($elm$html$Html$Attributes$attribute, 'aria-label', toggleLabel),
							$elm$html$Html$Events$onClick(config.eM)
						]),
					_List_fromArray(
						[
							$author$project$Modern$Icon$view($author$project$Modern$Icon$panel),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('nav-label')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(toggleLabel)
								]))
						]))
				])));
};
var $author$project$Modern$Icon$moon = $author$project$Modern$Icon$paths(
	_List_fromArray(
		['M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z']));
var $author$project$Modern$Icon$sun = _List_fromArray(
	[
		A2(
		$elm$svg$Svg$circle,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$cx('12'),
				$elm$svg$Svg$Attributes$cy('12'),
				$elm$svg$Svg$Attributes$r('4')
			]),
		_List_Nil),
		A2(
		$elm$svg$Svg$path,
		_List_fromArray(
			[
				$elm$svg$Svg$Attributes$d('M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4')
			]),
		_List_Nil)
	]);
var $author$project$Modern$Shell$themeButton = F2(
	function (theme, toggle) {
		var _v0 = function () {
			if (theme === 1) {
				return _Utils_Tuple2($author$project$Modern$Icon$sun, 'Switch to light theme');
			} else {
				return _Utils_Tuple2($author$project$Modern$Icon$moon, 'Switch to dark theme');
			}
		}();
		var icon = _v0.a;
		var label = _v0.b;
		return A2(
			$elm$html$Html$button,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$type_('button'),
					$elm$html$Html$Attributes$class('btn icon ghost'),
					$elm$html$Html$Attributes$title(label),
					A2($elm$html$Html$Attributes$attribute, 'aria-label', label),
					$elm$html$Html$Events$onClick(toggle)
				]),
			_List_fromArray(
				[
					$author$project$Modern$Icon$view(icon)
				]));
	});
var $author$project$Modern$Shell$view = F3(
	function (config, attrs, content) {
		return A2(
			$elm$html$Html$div,
			A2(
				$elm$core$List$cons,
				$elm$html$Html$Attributes$classList(
					_List_fromArray(
						[
							_Utils_Tuple2('shell', true),
							_Utils_Tuple2('collapsed', config.bG)
						])),
				attrs),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$header,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('topbar')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('brand')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('brand-mark')
										]),
									_List_Nil),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('brand-text')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h1,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(config.eK)
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('sub')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(config.eE)
												]))
										]))
								])),
							content.fO,
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('top-actions')
								]),
							_Utils_ap(
								content.e7,
								_List_fromArray(
									[
										A2($author$project$Modern$Shell$themeButton, config.eI, config.eN)
									])))
						])),
					$author$project$Modern$Shell$sidebar(config),
					content.fl
				]));
	});
var $author$project$ReportApp$Back = {$: 1};
var $author$project$Modern$Icon$back = $author$project$Modern$Icon$paths(
	_List_fromArray(
		['M19 12H5', 'm12 19-7-7 7-7']));
var $author$project$Modern$Icon$viewSized = F2(
	function (px, icon) {
		return A2(
			$author$project$Modern$Icon$render,
			_List_fromArray(
				[
					$elm$svg$Svg$Attributes$width(
					$elm$core$String$fromInt(px)),
					$elm$svg$Svg$Attributes$height(
					$elm$core$String$fromInt(px))
				]),
			icon);
	});
var $author$project$ReportApp$viewBack = function (model) {
	return $elm$core$List$isEmpty(model.am) ? $elm$html$Html$text('') : A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('crumbs')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$button,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('linklike'),
						$elm$html$Html$Events$onClick($author$project$ReportApp$Back)
					]),
				_List_fromArray(
					[
						A2($author$project$Modern$Icon$viewSized, 12, $author$project$Modern$Icon$back),
						$elm$html$Html$text(' Back')
					]))
			]));
};
var $author$project$ReportApp$Heat = function (a) {
	return {$: 9, a: a};
};
var $author$project$ReportApp$Inspect = function (a) {
	return {$: 11, a: a};
};
var $author$project$Modern$Route$Person = function (a) {
	return {$: 2, a: a};
};
var $author$project$ReportApp$SetColumns = function (a) {
	return {$: 7, a: a};
};
var $author$project$ReportApp$SetOrder = function (a) {
	return {$: 8, a: a};
};
var $author$project$ReportApp$SetSearch = function (a) {
	return {$: 5, a: a};
};
var $author$project$ReportApp$SortPeople = function (a) {
	return {$: 10, a: a};
};
var $author$project$Modern$Stats$filtersActive = F2(
	function (report, filters) {
		return !_Utils_eq(
			filters,
			$author$project$Modern$Stats$allFilters(report));
	});
var $author$project$Modern$Ui$heading = F2(
	function (name, description) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('page-head')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$h2,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text(name)
								])),
							A2(
							$elm$html$Html$p,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text(description)
								]))
						]))
				]));
	});
var $author$project$Modern$Stats$inPeriod = F2(
	function (filters, ym) {
		return (_Utils_cmp(ym, filters.bo) > -1) && (_Utils_cmp(ym, filters.bD) < 1);
	});
var $author$project$Modern$Data$scopeMonth = function (pr) {
	return $author$project$Modern$Data$month(
		A2($elm$core$Maybe$withDefault, pr.f9, pr.a0));
};
var $author$project$Modern$Stats$scoped = function (filters) {
	return $elm$core$List$filter(
		function (p) {
			return A2($elm$core$Set$member, p.kT, filters.eV) && A2(
				$author$project$Modern$Stats$inPeriod,
				filters,
				$author$project$Modern$Data$scopeMonth(p));
		});
};
var $author$project$Modern$Reference$churn = F2(
	function (filters, report) {
		var row = function (c) {
			return A2(
				$elm$core$List$map,
				$elm$html$Html$text,
				_List_fromArray(
					[
						c.jI,
						c.eg,
						A2(
						$elm$core$Maybe$withDefault,
						'—',
						A2($elm$core$Maybe$map, $elm$core$String$fromInt, c.d5)),
						c.kT,
						A2(
						$elm$core$Maybe$withDefault,
						'N/A',
						A2(
							$elm$core$Maybe$map,
							function (p) {
								return A2($author$project$Modern$Format$decimal, 1, p) + '%';
							},
							c.fF)),
						A2(
						$elm$core$Maybe$withDefault,
						'N/A',
						A2($elm$core$Maybe$map, $author$project$Modern$Format$int, c.jO)),
						$author$project$Modern$Format$int(c.cx),
						$author$project$Modern$Format$int(c.ee)
					]));
		};
		var keys = $elm$core$Set$fromList(
			A2(
				$elm$core$List$map,
				function (p) {
					return _Utils_Tuple2(p.eg, p.bP);
				},
				A2($author$project$Modern$Stats$scoped, filters, report.bx)));
		var ranked = A2(
			$elm$core$List$sortBy,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.fF;
				},
				A2(
					$elm$core$Basics$composeR,
					$elm$core$Maybe$withDefault(-1),
					$elm$core$Basics$negate)),
			A2(
				$elm$core$List$filter,
				function (c) {
					return (!A2($author$project$Modern$Stats$filtersActive, report, filters)) || A2(
						$elm$core$Maybe$withDefault,
						false,
						A2(
							$elm$core$Maybe$map,
							function (id) {
								return A2(
									$elm$core$Set$member,
									_Utils_Tuple2(c.eg, id),
									keys);
							},
							c.d5));
				},
				report.fE));
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2($author$project$Modern$Ui$heading, 'High-churn files', 'Changed lines relative to file size before the PR. N/A means no usable baseline.'),
					A4(
					$author$project$Modern$Ui$card,
					12,
					'Files by churn',
					'Highest churn first',
					_List_fromArray(
						[
							A2(
							$author$project$Modern$Ui$listTable,
							_List_fromArray(
								['File', 'Repository', 'PR', 'Contributor', 'Churn', 'Pre-PR lines', 'Added', 'Removed']),
							A2($elm$core$List$map, row, ranked))
						]))
				]));
	});
var $elm$html$Html$dd = _VirtualDom_node('dd');
var $elm$html$Html$dl = _VirtualDom_node('dl');
var $elm$html$Html$dt = _VirtualDom_node('dt');
var $author$project$Modern$Ui$grid = $elm$html$Html$div(
	_List_fromArray(
		[
			$elm$html$Html$Attributes$class('grid bento')
		]));
var $author$project$Modern$Ui$search = $author$project$Modern$Ui$searchField('report-search');
var $elm$html$Html$code = _VirtualDom_node('code');
var $author$project$Coefficients$f2 = $myrho$elm_round$Round$round(2);
var $elm$html$Html$h4 = _VirtualDom_node('h4');
var $author$project$Coefficients$subTable = F4(
	function (label, leadIn, headers, rows) {
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$h4,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(label)
						])),
					function () {
					if (!leadIn.$) {
						var p_ = leadIn.a;
						return A2(
							$elm$html$Html$p,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text(p_)
								]));
					} else {
						return $elm$html$Html$text('');
					}
				}(),
					A2(
					$elm$html$Html$table,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('coefficients')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$thead,
							_List_Nil,
							_List_fromArray(
								[
									A2(
									$elm$html$Html$tr,
									_List_Nil,
									A2(
										$elm$core$List$map,
										function (h) {
											return A2(
												$elm$html$Html$th,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text(h)
													]));
										},
										headers))
								])),
							A2(
							$elm$html$Html$tbody,
							_List_Nil,
							A2(
								$elm$core$List$map,
								function (row) {
									return A2(
										$elm$html$Html$tr,
										_List_Nil,
										A2(
											$elm$core$List$map,
											function (cell) {
												return A2(
													$elm$html$Html$td,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text(cell)
														]));
											},
											row));
								},
								rows))
						]))
				]));
	});
var $author$project$Coefficients$complexityMultiplierTable = F2(
	function (adjusted, c) {
		return A4(
			$author$project$Coefficients$subTable,
			'Complexity Multiplier',
			$elm$core$Maybe$Just(
				'Stacks on the bucket weight above; result capped at ' + ($author$project$Coefficients$f2(c.fK) + ('.' + (adjusted ? ' Adjusted from the report\'s own defaults via the panel above.' : '')))),
			_List_fromArray(
				['Complexity', 'Multiplier']),
			_List_fromArray(
				[
					_List_fromArray(
					[
						'Plain',
						$author$project$Coefficients$f2(c.fM)
					]),
					_List_fromArray(
					[
						'Branching',
						$author$project$Coefficients$f2(c.fJ)
					]),
					_List_fromArray(
					[
						'Nested',
						$author$project$Coefficients$f2(c.fL)
					])
				]));
	});
var $author$project$Coefficients$contentTypeFactorsTable = F3(
	function (adjusted, w, f) {
		return A4(
			$author$project$Coefficients$subTable,
			'Content-Type Factors',
			$elm$core$Maybe$Just(
				'Stacks alongside the bucket weight and complexity multiplier (Production/Test/Comment/Doc/Traceability Pts). Production/Test away from 1.0 breaks the usual guarantee that Production + Test + Comment + Doc Pts sum to Added Points exactly -- a deliberate tradeoff, not a bug.' + (adjusted ? ' Adjusted from the report\'s own defaults via the panel above.' : '')),
			_List_fromArray(
				['Factor', 'Weight']),
			_List_fromArray(
				[
					_List_fromArray(
					[
						'Production',
						$author$project$Coefficients$f2(f.gt)
					]),
					_List_fromArray(
					[
						'Test',
						$author$project$Coefficients$f2(f.gu)
					]),
					_List_fromArray(
					[
						'Comment',
						$author$project$Coefficients$f2(f.gr)
					]),
					_List_fromArray(
					[
						'Doc',
						$author$project$Coefficients$f2(f.gs)
					]),
					_List_fromArray(
					[
						'Blank',
						$author$project$Coefficients$f2(w.bH.gq)
					])
				]));
	});
var $author$project$Coefficients$percent = function (fraction) {
	return A2($myrho$elm_round$Round$round, 0, fraction * 100) + '%';
};
var $author$project$Coefficients$noveltyBucketWeightsTable = F2(
	function (adjusted, b) {
		return A4(
			$author$project$Coefficients$subTable,
			'Novelty Bucket Weights (Added Points)',
			$elm$core$Maybe$Just(
				'Keyed by edit_fraction, the share of a change unit\'s tokens that changed.' + (adjusted ? ' Adjusted from the report\'s own defaults via the panel above.' : '')),
			_List_fromArray(
				['Bucket', 'Weight', 'Applies When']),
			_List_fromArray(
				[
					_List_fromArray(
					[
						'Formatting',
						$author$project$Coefficients$f2(b.fq),
						'Whitespace/reflow only'
					]),
					_List_fromArray(
					[
						'Low',
						$author$project$Coefficients$f2(b.fs),
						'edit_fraction < ' + $author$project$Coefficients$percent(b.kt)
					]),
					_List_fromArray(
					[
						'Medium-Low',
						$author$project$Coefficients$f2(b.fu),
						'edit_fraction < ' + $author$project$Coefficients$percent(b.ku)
					]),
					_List_fromArray(
					[
						'Medium-High',
						$author$project$Coefficients$f2(b.ft),
						'edit_fraction < ' + $author$project$Coefficients$percent(b.eJ)
					]),
					_List_fromArray(
					[
						'High',
						$author$project$Coefficients$f2(b.fr),
						'edit_fraction >= ' + $author$project$Coefficients$percent(b.eJ)
					]),
					_List_fromArray(
					[
						'Move',
						$author$project$Coefficients$f2(b.fv),
						'Whole-file move/rename, reused content'
					]),
					_List_fromArray(
					[
						'New',
						$author$project$Coefficients$f2(b.fw),
						'No match anywhere'
					])
				]));
	});
var $author$project$Coefficients$removedPointsTable = function (w) {
	return A4(
		$author$project$Coefficients$subTable,
		'Removed Points',
		$elm$core$Maybe$Nothing,
		_List_fromArray(
			['Coefficient', 'Weight', 'Applies To']),
		_List_fromArray(
			[
				_List_fromArray(
				[
					'removed_content_weight (flat)',
					$author$project$Coefficients$f2(w.bH.jY),
					'Content deleted with nothing reused/moved elsewhere -- never split by bucket or content-type.'
				])
			]));
};
var $author$project$Coefficients$sizeUnitTable = function (w) {
	return A4(
		$author$project$Coefficients$subTable,
		'Size Unit',
		$elm$core$Maybe$Nothing,
		_List_fromArray(
			['Coefficient', 'Value', 'Meaning']),
		_List_fromArray(
			[
				_List_fromArray(
				[
					'tokens_per_unit',
					$author$project$Coefficients$f2(w.cN.kF),
					'Substantive tokens (code with whitespace/most punctuation stripped) = 1.00 size unit, the quantity every weight/factor above multiplies.'
				])
			]));
};
var $author$project$Coefficients$traceabilityPtsTable = F2(
	function (adjusted, effectiveTraceabilityWeight) {
		return A4(
			$author$project$Coefficients$subTable,
			'Traceability Pts',
			adjusted ? $elm$core$Maybe$Just('Adjusted from the report\'s own defaults via the panel above.') : $elm$core$Maybe$Nothing,
			_List_fromArray(
				['Coefficient', 'Weight', 'Applies To']),
			_List_fromArray(
				[
					_List_fromArray(
					[
						'traceability_weight (per tagged occurrence)',
						$author$project$Coefficients$f2(effectiveTraceabilityWeight),
						'Off by default -- empty effort_weights.traceability.traceability_tag_patterns unless your config sets it.'
					])
				]));
	});
var $author$project$Coefficients$view = F5(
	function (effectiveBuckets, effectiveComplexity, effectiveContentFactors, effectiveTraceabilityWeight, w) {
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$h3,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text('Coefficients (Weighted Change Score)')
						])),
					A2(
					$elm$html$Html$p,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text('These are the actual coefficients used to produce this report -- the model\'s built-in defaults merged with any '),
							A2(
							$elm$html$Html$code,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('effort_weights:')
								])),
							$elm$html$Html$text(' override from '),
							A2(
							$elm$html$Html$code,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('report_settings.yaml')
								])),
							$elm$html$Html$text('.')
						])),
					A2(
					$author$project$Coefficients$noveltyBucketWeightsTable,
					!_Utils_eq(effectiveBuckets, w.fx),
					effectiveBuckets),
					A2(
					$author$project$Coefficients$complexityMultiplierTable,
					!_Utils_eq(effectiveComplexity, w.cN),
					effectiveComplexity),
					A3(
					$author$project$Coefficients$contentTypeFactorsTable,
					!_Utils_eq(effectiveContentFactors, w.bH),
					w,
					effectiveContentFactors),
					$author$project$Coefficients$removedPointsTable(w),
					A2(
					$author$project$Coefficients$traceabilityPtsTable,
					!_Utils_eq(effectiveTraceabilityWeight, w.kK.kO),
					effectiveTraceabilityWeight),
					$author$project$Coefficients$sizeUnitTable(w)
				]));
	});
var $author$project$Modern$Reference$glossary = F3(
	function (query, change, data) {
		var l = data.hs;
		var groups = _List_fromArray(
			[
				_Utils_Tuple2('Pull requests', l.j0),
				_Utils_Tuple2('Delivered work', l.c8),
				_Utils_Tuple2('Velocity', l.hy),
				_Utils_Tuple2('Modules', l.iE),
				_Utils_Tuple2('Churn', l.fE),
				_Utils_Tuple2('Weighted change', l.kX),
				_Utils_Tuple2(
				'Method notes',
				A2(
					$elm$core$List$map,
					$elm$core$Tuple$pair('Scoring'),
					_Utils_ap(data.jz.e$, data.jz.kY)))
			]);
		var group = function (_v2) {
			var name = _v2.a;
			var entries = _v2.b;
			var term = function (_v1) {
				var label = _v1.a;
				var meaning = _v1.b;
				return _List_fromArray(
					[
						A2(
						$elm$html$Html$dt,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(label)
							])),
						A2(
						$elm$html$Html$dd,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(meaning)
							]))
					]);
			};
			var matches = A2(
				$elm$core$List$filter,
				function (_v0) {
					var label = _v0.a;
					var definition = _v0.b;
					return A2(
						$elm$core$String$contains,
						$elm$core$String$toLower(query),
						$elm$core$String$toLower(name + (' ' + (label + (' ' + definition)))));
				},
				entries);
			return $elm$core$List$isEmpty(matches) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(
				A4(
					$author$project$Modern$Ui$card,
					12,
					name,
					'',
					_List_fromArray(
						[
							A2(
							$elm$html$Html$dl,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('gloss')
								]),
							A2($elm$core$List$concatMap, term, matches))
						])));
		};
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2($author$project$Modern$Ui$heading, 'Glossary', 'Definitions and scoring notes from the generated report.'),
					A3($author$project$Modern$Ui$search, 'Find a definition', query, change),
					$author$project$Modern$Ui$grid(
					A2($elm$core$List$filterMap, group, groups)),
					function () {
					if (query === '') {
						var w = data.kZ;
						return A4(
							$author$project$Modern$Ui$card,
							12,
							'Report coefficients',
							'Original scan settings, before local adjustments.',
							_List_fromArray(
								[
									A5($author$project$Coefficients$view, w.fx, w.cN, w.bH, w.kK.kO, w)
								]));
					} else {
						return $elm$html$Html$text('');
					}
				}()
				]));
	});
var $author$project$Modern$Chart$percent = F2(
	function (value, total) {
		return $elm$core$String$fromFloat(
			(100 * value) / A2($elm$core$Basics$max, 1, total)) + '%';
	});
var $author$project$Modern$Chart$bars = F2(
	function (color, rows) {
		var high = A2(
			$elm$core$Basics$max,
			1,
			A2(
				$elm$core$Maybe$withDefault,
				1,
				$elm$core$List$maximum(
					A2(
						$elm$core$List$map,
						function (_v2) {
							var n = _v2.b;
							return n;
						},
						rows))));
		var bar = function (_v1) {
			var name = _v1.a;
			var n = _v1.b;
			var msg = _v1.c;
			var label = function () {
				if (!msg.$) {
					var click = msg.a;
					return A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('linklike'),
								$elm$html$Html$Events$onClick(click)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(name)
							]));
				} else {
					return $elm$html$Html$text(name);
				}
			}();
			return A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('rank')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$span,
						_List_Nil,
						_List_fromArray(
							[label])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('track')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										A2(
										$elm$html$Html$Attributes$style,
										'width',
										A2($author$project$Modern$Chart$percent, n, high)),
										A2($elm$html$Html$Attributes$style, 'background', color)
									]),
								_List_Nil)
							])),
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('num')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								$author$project$Modern$Format$int(n))
							]))
					]));
		};
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			A2($elm$core$List$map, bar, rows));
	});
var $author$project$Modern$Format$signed = function (n) {
	return (n > 0) ? ('+' + $author$project$Modern$Format$int(n)) : $author$project$Modern$Format$int(n);
};
var $author$project$Modern$Reference$modules = function (report) {
	var row = function (m) {
		return A2(
			$elm$core$List$map,
			$elm$html$Html$text,
			_List_fromArray(
				[
					m.i2,
					$author$project$Modern$Format$int(m.c8.bx),
					$author$project$Modern$Format$int(m.c8.aB),
					$author$project$Modern$Format$int(m.c8.cx),
					$author$project$Modern$Format$int(m.c8.ee),
					$author$project$Modern$Format$signed(m.c8.i4),
					$author$project$Modern$Format$int(m.cJ.bx)
				]));
	};
	var ranked = A2(
		$elm$core$List$sortBy,
		A2(
			$elm$core$Basics$composeL,
			A2(
				$elm$core$Basics$composeL,
				$elm$core$Basics$negate,
				function ($) {
					return $.cx;
				}),
			function ($) {
				return $.c8;
			}),
		A2(
			$elm$core$List$filter,
			A2(
				$elm$core$Basics$composeL,
				$elm$core$Basics$not,
				function ($) {
					return $.jr;
				}),
			report.b$));
	var names = A2(
		$elm$core$List$map,
		function ($) {
			return $.i2;
		},
		A2(
			$elm$core$List$filter,
			function ($) {
				return $.jr;
			},
			report.b$));
	return A2(
		$elm$html$Html$div,
		_List_Nil,
		_List_fromArray(
			[
				A2($author$project$Modern$Ui$heading, 'Modules', 'Full-report totals. These figures are aggregated at scan time and do not change with person or period filters. One PR can touch several modules.'),
				$author$project$Modern$Ui$grid(
				_List_fromArray(
					[
						A4(
						$author$project$Modern$Ui$card,
						6,
						'Delivered lines',
						'Added by merged PRs',
						_List_fromArray(
							[
								A2(
								$author$project$Modern$Chart$bars,
								'var(--added)',
								A2(
									$elm$core$List$map,
									function (m) {
										return _Utils_Tuple3(m.i2, m.c8.cx, $elm$core$Maybe$Nothing);
									},
									ranked))
							])),
						A4(
						$author$project$Modern$Ui$card,
						6,
						'Changes that did not land',
						'Lines added on closed PRs',
						_List_fromArray(
							[
								A2(
								$author$project$Modern$Chart$bars,
								'var(--closed)',
								A2(
									$elm$core$List$map,
									function (m) {
										return _Utils_Tuple3(m.i2, m.cJ.cx, $elm$core$Maybe$Nothing);
									},
									A2(
										$elm$core$List$sortBy,
										A2(
											$elm$core$Basics$composeL,
											A2(
												$elm$core$Basics$composeL,
												$elm$core$Basics$negate,
												function ($) {
													return $.cx;
												}),
											function ($) {
												return $.cJ;
											}),
										ranked)))
							])),
						A4(
						$author$project$Modern$Ui$card,
						12,
						'Module detail',
						$elm$core$List$isEmpty(names) ? '' : ('No activity: ' + A2($elm$core$String$join, ', ', names)),
						_List_fromArray(
							[
								A2(
								$author$project$Modern$Ui$listTable,
								_List_fromArray(
									['Module', 'Merged PRs', 'Changed files', 'Added', 'Removed', 'Net', 'Closed PRs']),
								A2($elm$core$List$map, row, ranked))
							]))
					]))
			]));
};
var $author$project$Modern$Route$ClosedTab = 1;
var $author$project$Modern$Route$OpenTab = 2;
var $elm$core$Basics$modBy = _Basics_modBy;
var $author$project$Modern$Format$daysFromCivil = F3(
	function (y0, m, d) {
		var y = (m <= 2) ? (y0 - 1) : y0;
		var mp = A2($elm$core$Basics$modBy, 12, m + 9);
		var era = (((y >= 0) ? y : (y - 399)) / 400) | 0;
		var yoe = y - (era * 400);
		var doy = (((((153 * mp) + 2) / 5) | 0) + d) - 1;
		var doe = (((yoe * 365) + ((yoe / 4) | 0)) - ((yoe / 100) | 0)) + doy;
		return ((era * 146097) + doe) - 719468;
	});
var $elm$core$Maybe$map3 = F4(
	function (func, ma, mb, mc) {
		if (ma.$ === 1) {
			return $elm$core$Maybe$Nothing;
		} else {
			var a = ma.a;
			if (mb.$ === 1) {
				return $elm$core$Maybe$Nothing;
			} else {
				var b = mb.a;
				if (mc.$ === 1) {
					return $elm$core$Maybe$Nothing;
				} else {
					var c = mc.a;
					return $elm$core$Maybe$Just(
						A3(func, a, b, c));
				}
			}
		}
	});
var $author$project$Modern$Format$dayNumber = function (iso) {
	var part = F2(
		function (from, to) {
			return $elm$core$String$toInt(
				A3($elm$core$String$slice, from, to, iso));
		});
	return A4(
		$elm$core$Maybe$map3,
		F3(
			function (y, m, d) {
				return A3($author$project$Modern$Format$daysFromCivil, y, m, d) + function () {
					var _v0 = _Utils_Tuple3(
						A2(part, 11, 13),
						A2(part, 14, 16),
						A2(part, 17, 19));
					if (((!_v0.a.$) && (!_v0.b.$)) && (!_v0.c.$)) {
						var h = _v0.a.a;
						var minutes = _v0.b.a;
						var s = _v0.c.a;
						return (((h * 3600) + (minutes * 60)) + s) / 86400;
					} else {
						return 0;
					}
				}();
			}),
		A2(part, 0, 4),
		A2(part, 5, 7),
		A2(part, 8, 10));
};
var $author$project$Modern$Stats$ageDays = F2(
	function (asOf, pr) {
		return (pr.kh === 2) ? A3(
			$elm$core$Maybe$map2,
			$elm$core$Basics$sub,
			A2($elm$core$Maybe$andThen, $author$project$Modern$Format$dayNumber, asOf),
			$author$project$Modern$Format$dayNumber(pr.f9)) : $elm$core$Maybe$Nothing;
	});
var $author$project$Modern$Chart$changes = function (rows) {
	var maxRemoved = A2(
		$elm$core$Maybe$withDefault,
		0,
		$elm$core$List$maximum(
			A2(
				$elm$core$List$map,
				function ($) {
					return $.ee;
				},
				rows)));
	var maxAdded = A2(
		$elm$core$Maybe$withDefault,
		0,
		$elm$core$List$maximum(
			A2(
				$elm$core$List$map,
				function ($) {
					return $.cx;
				},
				rows)));
	var scale = A2($elm$core$Basics$max, 1, maxRemoved + maxAdded);
	var mark = F3(
		function (color, left, length) {
			return A2(
				$elm$html$Html$span,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$Attributes$style,
						'left',
						A2($author$project$Modern$Chart$percent, left, scale)),
						A2(
						$elm$html$Html$Attributes$style,
						'width',
						A2($author$project$Modern$Chart$percent, length, scale)),
						A2($elm$html$Html$Attributes$style, 'background', color)
					]),
				_List_Nil);
		});
	var row = function (item) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('delta-row')
				]),
			_List_fromArray(
				[
					function () {
					var _v0 = item.j9;
					if (!_v0.$) {
						var msg = _v0.a;
						return A2(
							$elm$html$Html$button,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('linklike'),
									$elm$html$Html$Events$onClick(msg)
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(item.hp)
								]));
					} else {
						return $elm$html$Html$text(item.hp);
					}
				}(),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('num')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							'−' + $author$project$Modern$Format$int(item.ee))
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('delta-track')
						]),
					_List_fromArray(
						[
							A3(mark, 'var(--removed)', maxRemoved - item.ee, item.ee),
							A3(mark, 'var(--added)', maxRemoved, item.cx)
						])),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('num')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							'+' + $author$project$Modern$Format$int(item.cx))
						]))
				]));
	};
	return A2(
		$elm$html$Html$div,
		_List_Nil,
		A2($elm$core$List$map, row, rows));
};
var $author$project$Modern$Stats$cycleDays = function (pr) {
	return (!pr.kh) ? A3(
		$elm$core$Maybe$map2,
		$elm$core$Basics$sub,
		A2($elm$core$Maybe$andThen, $author$project$Modern$Format$dayNumber, pr.a0),
		$author$project$Modern$Format$dayNumber(pr.f9)) : $elm$core$Maybe$Nothing;
};
var $author$project$Modern$Format$days = function (d) {
	return (d < 1) ? '<1 d' : ($elm$core$String$fromInt(
		$elm$core$Basics$round(d)) + ' d');
};
var $author$project$Modern$Activity$drillDescription = F2(
	function (pullRequests, description) {
		if (!pullRequests.$) {
			return description + ' Select a month for its merged PRs.';
		} else {
			return description;
		}
	});
var $author$project$Modern$Chart$monthlyWith = F3(
	function (months, series, drill) {
		var maximum = A2(
			$elm$core$Maybe$withDefault,
			1,
			$elm$core$List$maximum(
				A2(
					$elm$core$List$concatMap,
					function (_v6) {
						var values = _v6.c;
						return values;
					},
					series)));
		var group = F2(
			function (index, month) {
				var values = A2(
					$elm$core$List$map,
					function (_v5) {
						var label = _v5.a;
						var color = _v5.b;
						var vs = _v5.c;
						return _Utils_Tuple3(
							label,
							color,
							A2(
								$elm$core$Maybe$withDefault,
								0,
								$elm$core$List$head(
									A2($elm$core$List$drop, index, vs))));
					},
					series);
				var description = $author$project$Modern$Format$monthLong(month) + (': ' + A2(
					$elm$core$String$join,
					', ',
					A2(
						$elm$core$List$map,
						function (_v4) {
							var l = _v4.a;
							var v = _v4.c;
							return l + (' ' + $author$project$Modern$Format$int(v));
						},
						values)));
				var body = _List_fromArray(
					[
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('month-bars')
							]),
						A2(
							$elm$core$List$map,
							function (_v3) {
								var color = _v3.b;
								var v = _v3.c;
								return A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											A2(
											$elm$html$Html$Attributes$style,
											'height',
											A2($author$project$Modern$Chart$percent, v, maximum)),
											A2($elm$html$Html$Attributes$style, 'background', color)
										]),
									_List_Nil);
							},
							values)),
						A2(
						$elm$html$Html$span,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(
								$author$project$Modern$Format$monthLong(month))
							]))
					]);
				var attrs = _List_fromArray(
					[
						$elm$html$Html$Attributes$class('month-group'),
						$elm$html$Html$Attributes$title(description),
						A2($elm$html$Html$Attributes$attribute, 'aria-label', description)
					]);
				if (!drill.$) {
					var select = drill.a;
					return A2(
						$elm$html$Html$button,
						A2(
							$elm$core$List$cons,
							$elm$html$Html$Events$onClick(
								select(month)),
							attrs),
						body);
				} else {
					return A2(
						$elm$html$Html$div,
						A2(
							$elm$core$List$cons,
							A2($elm$html$Html$Attributes$attribute, 'role', 'img'),
							attrs),
						_Utils_ap(
							body,
							A2(
								$elm$core$List$map,
								function (_v2) {
									var label = _v2.a;
									var value = _v2.c;
									return A2(
										$elm$html$Html$div,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												label + (' ' + $author$project$Modern$Format$int(value)))
											]));
								},
								values)));
				}
			});
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('legend')
						]),
					A2(
						$elm$core$List$map,
						function (_v0) {
							var l = _v0.a;
							var c = _v0.b;
							return A2(
								$elm$html$Html$span,
								_List_Nil,
								_List_fromArray(
									[
										A2(
										$elm$html$Html$span,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('swatch'),
												A2($elm$html$Html$Attributes$style, 'background', c)
											]),
										_List_Nil),
										$elm$html$Html$text(l)
									]));
						},
						series)),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('months-plot')
						]),
					A2($elm$core$List$indexedMap, group, months))
				]));
	});
var $author$project$Modern$Chart$monthly = F3(
	function (months, series, drill) {
		return A3(
			$author$project$Modern$Chart$monthlyWith,
			months,
			series,
			$elm$core$Maybe$Just(drill));
	});
var $author$project$Modern$Chart$monthlySummary = F2(
	function (months, series) {
		return A3($author$project$Modern$Chart$monthlyWith, months, series, $elm$core$Maybe$Nothing);
	});
var $author$project$Modern$Activity$monthly = F4(
	function (pullRequests, personName, months, series) {
		if (!pullRequests.$) {
			var go = pullRequests.a;
			return A3(
				$author$project$Modern$Chart$monthly,
				months,
				series,
				function (m) {
					return go(
						{
							iF: $elm$core$Maybe$Just(m),
							cp: 0,
							kT: personName
						});
				});
		} else {
			return A2($author$project$Modern$Chart$monthlySummary, months, series);
		}
	});
var $author$project$Modern$Activity$flow = F3(
	function (pullRequests, personName, series) {
		return A4(
			$author$project$Modern$Activity$monthly,
			pullRequests,
			personName,
			series.b1,
			_List_fromArray(
				[
					_Utils_Tuple3('Opened', 'var(--opened)', series.d_),
					_Utils_Tuple3('Merged', 'var(--merged)', series.aq),
					_Utils_Tuple3('Closed', 'var(--closed)', series.cJ)
				]));
	});
var $elm$core$List$sort = function (xs) {
	return A2($elm$core$List$sortBy, $elm$core$Basics$identity, xs);
};
var $author$project$Modern$Stats$median = function (xs) {
	var sorted = $elm$core$List$sort(xs);
	var n = $elm$core$List$length(sorted);
	var at = function (i) {
		return $elm$core$List$head(
			A2($elm$core$List$drop, i, sorted));
	};
	return (!n) ? $elm$core$Maybe$Nothing : ((A2($elm$core$Basics$modBy, 2, n) === 1) ? at((n / 2) | 0) : A3(
		$elm$core$Maybe$map2,
		F2(
			function (a, b) {
				return (a + b) / 2;
			}),
		at(((n / 2) | 0) - 1),
		at((n / 2) | 0)));
};
var $author$project$Modern$Ui$metricLink = F4(
	function (label, value, foot, href) {
		return A2(
			$elm$html$Html$a,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('card kpi'),
					$elm$html$Html$Attributes$href(href)
				]),
			A3($author$project$Modern$Ui$metricBody, label, value, foot));
	});
var $author$project$Modern$Stats$monthly = F2(
	function (months, prs) {
		var whenState = F3(
			function (state, f, p) {
				return _Utils_eq(p.kh, state) ? A2(
					$elm$core$Maybe$map,
					function (c) {
						return _Utils_Tuple2(
							$author$project$Modern$Data$month(c),
							f(p));
					},
					p.a0) : $elm$core$Maybe$Nothing;
			});
		var bump = F2(
			function (ym, n) {
				return A2(
					$elm$core$Dict$update,
					ym,
					function (v) {
						return $elm$core$Maybe$Just(
							A2($elm$core$Maybe$withDefault, 0, v) + n);
					});
			});
		var tally = function (pick) {
			var counts = A3(
				$elm$core$List$foldl,
				F2(
					function (p, acc) {
						var _v2 = pick(p);
						if (!_v2.$) {
							var _v3 = _v2.a;
							var ym = _v3.a;
							var n = _v3.b;
							return A3(bump, ym, n, acc);
						} else {
							return acc;
						}
					}),
				$elm$core$Dict$empty,
				prs);
			return A2(
				$elm$core$List$map,
				function (ym) {
					return A2(
						$elm$core$Maybe$withDefault,
						0,
						A2($elm$core$Dict$get, ym, counts));
				},
				months);
		};
		return {
			cx: tally(
				A2(
					whenState,
					0,
					function ($) {
						return $.cx;
					})),
			cJ: tally(
				A2(
					whenState,
					1,
					function (_v0) {
						return 1;
					})),
			aq: tally(
				A2(
					whenState,
					0,
					function (_v1) {
						return 1;
					})),
			b1: months,
			d_: tally(
				function (p) {
					return $elm$core$Maybe$Just(
						_Utils_Tuple2(
							$author$project$Modern$Data$month(p.f9),
							1));
				}),
			ee: tally(
				A2(
					whenState,
					0,
					function ($) {
						return $.ee;
					}))
		};
	});
var $author$project$Modern$Stats$monthsIn = F2(
	function (filters, report) {
		return A2(
			$elm$core$List$filter,
			$author$project$Modern$Stats$inPeriod(filters),
			report.b1);
	});
var $author$project$Modern$Stats$ofState = function (state) {
	return $elm$core$List$filter(
		function (p) {
			return _Utils_eq(p.kh, state);
		});
};
var $author$project$Modern$Stats$share = F2(
	function (part, whole) {
		return (!whole) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(part / whole);
	});
var $author$project$Modern$Stats$sumLines = function (f) {
	return $author$project$Modern$Stats$sumBy(
		function (p) {
			return A2(
				$elm$core$Maybe$withDefault,
				0,
				A2($elm$core$Maybe$map, f, p.dA));
		});
};
var $author$project$Modern$Stats$testShare = function (prs) {
	var withDetail = A2(
		$elm$core$List$filter,
		function (p) {
			return !_Utils_eq(p.dA, $elm$core$Maybe$Nothing);
		},
		prs);
	return A2(
		$author$project$Modern$Stats$share,
		A2(
			$author$project$Modern$Stats$sumLines,
			function ($) {
				return $.kq;
			},
			withDetail),
		A2(
			$author$project$Modern$Stats$sumBy,
			function ($) {
				return $.cx;
			},
			withDetail));
};
var $author$project$Modern$Stats$personStats = F4(
	function (filters, report, prs, user) {
		var mine = A2(
			$elm$core$List$filter,
			function (p) {
				return _Utils_eq(p.kT, user);
			},
			prs);
		var inScope = A2(
			$elm$core$List$filter,
			function (p) {
				return A2(
					$author$project$Modern$Stats$inPeriod,
					filters,
					$author$project$Modern$Data$scopeMonth(p));
			},
			mine);
		var merged = A2($author$project$Modern$Stats$ofState, 0, inScope);
		var added = A2(
			$author$project$Modern$Stats$sumBy,
			function ($) {
				return $.cx;
			},
			merged);
		return {
			cx: added,
			fa: inScope,
			cC: A2(
				$author$project$Modern$Stats$share,
				added,
				$elm$core$List$length(merged)),
			cJ: A2($author$project$Modern$Stats$ofState, 1, inScope),
			c3: $author$project$Modern$Stats$median(
				A2($elm$core$List$filterMap, $author$project$Modern$Stats$cycleDays, merged)),
			aq: merged,
			as: A2(
				$author$project$Modern$Stats$monthly,
				A2($author$project$Modern$Stats$monthsIn, filters, report),
				mine),
			jC: A2($author$project$Modern$Stats$ofState, 2, inScope),
			d3: A2(
				$author$project$Modern$Stats$sumBy,
				A2(
					$elm$core$Basics$composeR,
					$author$project$Modern$Stats$points,
					$elm$core$Maybe$withDefault(0)),
				merged),
			ee: A2(
				$author$project$Modern$Stats$sumBy,
				function ($) {
					return $.ee;
				},
				merged),
			ks: $author$project$Modern$Stats$testShare(merged),
			kT: user
		};
	});
var $author$project$Modern$Activity$personList = F2(
	function (filters, report) {
		return A2(
			$elm$core$List$sortBy,
			A2(
				$elm$core$Basics$composeL,
				$elm$core$Basics$negate,
				function ($) {
					return $.cx;
				}),
			A2(
				$elm$core$List$map,
				A3($author$project$Modern$Stats$personStats, filters, report, report.bx),
				$elm$core$Set$toList(filters.eV)));
	});
var $author$project$Modern$Activity$prQuery = function (tab) {
	return {iF: $elm$core$Maybe$Nothing, cp: tab, kT: $elm$core$Maybe$Nothing};
};
var $author$project$Modern$Activity$overview = F3(
	function (nav, filters, report) {
		var team = A2($author$project$Modern$Activity$personList, filters, report);
		var series = A2(
			$author$project$Modern$Stats$monthly,
			A2($author$project$Modern$Stats$monthsIn, filters, report),
			A2(
				$elm$core$List$filter,
				function (p) {
					return A2($elm$core$Set$member, p.kT, filters.eV);
				},
				report.bx));
		var scoped = A2($author$project$Modern$Stats$scoped, filters, report.bx);
		var prTile = F4(
			function (title, value, note, tab) {
				return A4(
					$author$project$Modern$Ui$metric,
					title,
					value,
					note,
					A2(
						$elm$core$Maybe$map,
						function (go) {
							return go(
								$author$project$Modern$Activity$prQuery(tab));
						},
						nav.ag));
			});
		var portion = A2(
			$elm$core$Basics$composeR,
			$elm$core$Maybe$map($author$project$Modern$Format$pct),
			$elm$core$Maybe$withDefault('—'));
		var peopleTile = F3(
			function (title, value, note) {
				return A4(
					$author$project$Modern$Ui$metric,
					title,
					value,
					note,
					$elm$core$Maybe$Just(nav.d1));
			});
		var open = A2($author$project$Modern$Stats$ofState, 2, scoped);
		var merged = A2($author$project$Modern$Stats$ofState, 0, scoped);
		var r = A2(
			$author$project$Modern$Stats$sumBy,
			function ($) {
				return $.ee;
			},
			merged);
		var closed = A2($author$project$Modern$Stats$ofState, 1, scoped);
		var a = A2(
			$author$project$Modern$Stats$sumBy,
			function ($) {
				return $.cx;
			},
			merged);
		var insight = function () {
			var _v2 = $elm$core$List$head(team);
			if (!_v2.$) {
				var first = _v2.a;
				return (a > 0) ? (first.kT + (' accounts for ' + (portion(
					A2($author$project$Modern$Stats$share, first.cx, a)) + ' of lines added by merged PRs.'))) : 'No delivered lines in this selection.';
			} else {
				return 'No contributors in this selection.';
			}
		}();
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2($author$project$Modern$Ui$heading, 'Overview', 'Delivery and work in progress for the selected people and period.'),
					$author$project$Modern$Ui$kpis(
					_List_fromArray(
						[
							A4(
							prTile,
							'Merged PRs',
							$author$project$Modern$Format$int(
								$elm$core$List$length(merged)),
							'Delivered in period',
							0),
							A3(
							peopleTile,
							'Lines added',
							$author$project$Modern$Format$int(a),
							$author$project$Modern$Format$int(r) + ' removed'),
							A3(
							peopleTile,
							'Net change',
							$author$project$Modern$Format$signed(a - r),
							'Added minus removed'),
							A4(
							prTile,
							'Merge rate',
							portion(
								A2(
									$author$project$Modern$Stats$share,
									$elm$core$List$length(merged),
									$elm$core$List$length(merged) + $elm$core$List$length(closed))),
							'Of completed PRs',
							1),
							A4(
							prTile,
							'Median cycle',
							A2(
								$elm$core$Maybe$withDefault,
								'—',
								A2(
									$elm$core$Maybe$map,
									$author$project$Modern$Format$days,
									$author$project$Modern$Stats$median(
										A2($elm$core$List$filterMap, $author$project$Modern$Stats$cycleDays, merged)))),
							'Creation to merge',
							0),
							A3(
							peopleTile,
							'Test share',
							portion(
								$author$project$Modern$Stats$testShare(merged)),
							'Of added lines'),
							A3(
							peopleTile,
							'Contributors',
							$author$project$Modern$Format$int(
								$elm$core$List$length(
									A2(
										$elm$core$List$filter,
										A2(
											$elm$core$Basics$composeL,
											A2($elm$core$Basics$composeL, $elm$core$Basics$not, $elm$core$List$isEmpty),
											function ($) {
												return $.aq;
											}),
										team))),
							'With delivered work'),
							function () {
							var _v0 = nav.dZ;
							if (!_v0.$) {
								var href = _v0.a;
								return A4(
									$author$project$Modern$Ui$metricLink,
									'Open PRs',
									nav.bW ? $author$project$Modern$Format$int(
										$elm$core$List$length(open)) : 'Not scanned',
									'Open the Board →',
									href);
							} else {
								return A4(
									prTile,
									'Open PRs',
									$author$project$Modern$Format$int(
										$elm$core$List$length(open)),
									'Still in progress',
									2);
							}
						}()
						])),
					$author$project$Modern$Ui$grid(
					_Utils_ap(
						_List_fromArray(
							[
								A4(
								$author$project$Modern$Ui$card,
								8,
								'PR flow by month',
								A2($author$project$Modern$Activity$drillDescription, nav.ag, 'Opened by creation date; merged and closed by completion date.'),
								_List_fromArray(
									[
										A3($author$project$Modern$Activity$flow, nav.ag, $elm$core$Maybe$Nothing, series)
									])),
								A4(
								$author$project$Modern$Ui$card,
								4,
								'In this period',
								'From the selected PRs',
								_List_fromArray(
									[
										A2(
										$elm$html$Html$p,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(insight)
											])),
										A2(
										$elm$html$Html$p,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$author$project$Modern$Format$int(
													$elm$core$List$length(closed)) + ' closed without merging.')
											])),
										A2(
										$elm$core$Maybe$withDefault,
										$elm$html$Html$text(''),
										A2(
											$elm$core$Maybe$map,
											function (go) {
												return A2(
													$author$project$Modern$Ui$action,
													'Explore pull requests →',
													go(
														$author$project$Modern$Activity$prQuery(0)));
											},
											nav.ag))
									])),
								A4(
								$author$project$Modern$Ui$card,
								6,
								'Delivered lines by person',
								'Removed ← shared zero → Added',
								_List_fromArray(
									[
										$author$project$Modern$Chart$changes(
										A2(
											$elm$core$List$map,
											function (s) {
												return {
													cx: s.cx,
													hp: s.kT,
													ee: s.ee,
													j9: $elm$core$Maybe$Just(
														nav.bw(s.kT))
												};
											},
											team))
									])),
								A4(
								$author$project$Modern$Ui$card,
								6,
								'Effort mix',
								'Share of added points by kind of change, not time spent',
								_List_fromArray(
									[
										A2(
										$author$project$Modern$Chart$composition,
										'nv',
										$author$project$Modern$Stats$noveltySegments(merged)),
										A2(
										$elm$core$Maybe$withDefault,
										$elm$html$Html$text(''),
										A2(
											$elm$core$Maybe$map,
											$author$project$Modern$Ui$action('Explore effort →'),
											nav.da))
									]))
							]),
						_Utils_ap(
							function () {
								var _v1 = nav.b$;
								if (!_v1.$) {
									var modules = _v1.a;
									return _List_fromArray(
										[
											A4(
											$author$project$Modern$Ui$card,
											6,
											'Top modules',
											'Lines added by merged PRs · full report, independent of filters',
											_List_fromArray(
												[
													A2(
													$author$project$Modern$Chart$bars,
													'var(--added)',
													A2(
														$elm$core$List$map,
														function (m) {
															return _Utils_Tuple3(
																m.i2,
																m.c8.cx,
																$elm$core$Maybe$Just(modules));
														},
														A2(
															$elm$core$List$take,
															5,
															A2(
																$elm$core$List$sortBy,
																A2(
																	$elm$core$Basics$composeL,
																	A2(
																		$elm$core$Basics$composeL,
																		$elm$core$Basics$negate,
																		function ($) {
																			return $.cx;
																		}),
																	function ($) {
																		return $.c8;
																	}),
																A2(
																	$elm$core$List$filter,
																	A2(
																		$elm$core$Basics$composeL,
																		$elm$core$Basics$not,
																		function ($) {
																			return $.jr;
																		}),
																	report.b$)))))
												]))
										]);
								} else {
									return _List_Nil;
								}
							}(),
							nav.bW ? _List_fromArray(
								[
									A4(
									$author$project$Modern$Ui$card,
									6,
									'Oldest open work',
									'Age as of the latest activity in this report',
									_List_fromArray(
										[
											A2(
											$author$project$Modern$Ui$listTable,
											_List_fromArray(
												['PR', 'Age']),
											A2(
												$elm$core$List$map,
												function (p) {
													return _List_fromArray(
														[
															nav.b8(p),
															$elm$html$Html$text(
															A2(
																$elm$core$Maybe$withDefault,
																'—',
																A2(
																	$elm$core$Maybe$map,
																	$author$project$Modern$Format$days,
																	A2($author$project$Modern$Stats$ageDays, report.fe, p))))
														]);
												},
												A2(
													$elm$core$List$take,
													5,
													A2(
														$elm$core$List$sortBy,
														function ($) {
															return $.f9;
														},
														open))))
										]))
								]) : _List_Nil)))
				]));
	});
var $author$project$Modern$Activity$Count = 2;
var $author$project$Modern$Activity$Cycle = 3;
var $author$project$Modern$Activity$Lines = 1;
var $author$project$Modern$Activity$Name = 1;
var $author$project$Modern$Activity$Openings = 2;
var $elm$svg$Svg$Attributes$class = _VirtualDom_attribute('class');
var $elm$core$List$minimum = function (list) {
	if (list.b) {
		var x = list.a;
		var xs = list.b;
		return $elm$core$Maybe$Just(
			A3($elm$core$List$foldl, $elm$core$Basics$min, x, xs));
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $elm$svg$Svg$Attributes$points = _VirtualDom_attribute('points');
var $elm$svg$Svg$polyline = $elm$svg$Svg$trustedNode('polyline');
var $elm$svg$Svg$text = $elm$virtual_dom$VirtualDom$text;
var $elm$svg$Svg$title = $elm$svg$Svg$trustedNode('title');
var $author$project$Modern$Chart$spark = F2(
	function (color, values) {
		var lo = A2(
			$elm$core$Basics$min,
			0,
			A2(
				$elm$core$Maybe$withDefault,
				0,
				$elm$core$List$minimum(values)));
		var hi = A2(
			$elm$core$Basics$max,
			lo + 1,
			A2(
				$elm$core$Maybe$withDefault,
				0,
				$elm$core$List$maximum(values)));
		var point = F2(
			function (i, n) {
				return $elm$core$String$fromFloat(
					(90 * i) / A2(
						$elm$core$Basics$max,
						1,
						$elm$core$List$length(values) - 1)) + (',' + $elm$core$String$fromFloat(22 - ((20 * (n - lo)) / (hi - lo))));
			});
		return A2(
			$elm$svg$Svg$svg,
			_List_fromArray(
				[
					$elm$svg$Svg$Attributes$class('spark'),
					$elm$svg$Svg$Attributes$viewBox('0 0 92 26'),
					$elm$svg$Svg$Attributes$width('92'),
					$elm$svg$Svg$Attributes$height('26')
				]),
			_List_fromArray(
				[
					A2(
					$elm$svg$Svg$title,
					_List_Nil,
					_List_fromArray(
						[
							$elm$svg$Svg$text(
							A2(
								$elm$core$String$join,
								' → ',
								A2($elm$core$List$map, $author$project$Modern$Format$int, values)))
						])),
					A2(
					$elm$svg$Svg$polyline,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$fill('none'),
							$elm$svg$Svg$Attributes$stroke(color),
							$elm$svg$Svg$Attributes$strokeWidth('2'),
							$elm$svg$Svg$Attributes$points(
							A2(
								$elm$core$String$join,
								' ',
								A2($elm$core$List$indexedMap, point, values)))
						]),
					_List_Nil)
				]));
	});
var $author$project$Modern$Activity$people = F7(
	function (nav, metric, setMetric, order, setOrder, filters, report) {
		var values = function (series) {
			switch (metric) {
				case 0:
					return series.aq;
				case 1:
					return series.cx;
				default:
					return series.d_;
			}
		};
		var team = function () {
			switch (order) {
				case 0:
					return $elm$core$Basics$identity;
				case 1:
					return $elm$core$List$sortBy(
						function ($) {
							return $.kT;
						});
				case 2:
					return $elm$core$List$sortBy(
						A2(
							$elm$core$Basics$composeL,
							A2($elm$core$Basics$composeL, $elm$core$Basics$negate, $elm$core$List$length),
							function ($) {
								return $.aq;
							}));
				default:
					return $elm$core$List$sortBy(
						A2(
							$elm$core$Basics$composeR,
							function ($) {
								return $.c3;
							},
							A2(
								$elm$core$Basics$composeR,
								$elm$core$Maybe$withDefault(-1),
								$elm$core$Basics$negate)));
			}
		}()(
			A2($author$project$Modern$Activity$personList, filters, report));
		var peak = A2(
			$elm$core$Basics$max,
			1,
			A2(
				$elm$core$Maybe$withDefault,
				1,
				$elm$core$List$maximum(
					A2(
						$elm$core$List$concatMap,
						A2(
							$elm$core$Basics$composeR,
							function ($) {
								return $.as;
							},
							values),
						team))));
		var metricName = function () {
			switch (metric) {
				case 0:
					return 'Merged PRs';
				case 1:
					return 'Lines added';
				default:
					return 'Opened PRs';
			}
		}();
		var cell = function (v) {
			return $elm$html$Html$text(
				$author$project$Modern$Format$int(v));
		};
		var heat = function (s) {
			return A2(
				$elm$core$List$cons,
				A2(
					$author$project$Modern$Ui$action,
					s.kT,
					nav.bw(s.kT)),
				A3(
					$elm$core$List$map2,
					F2(
						function (month, n) {
							var level = $elm$core$String$fromInt(
								$elm$core$Basics$ceiling((5 * n) / peak));
							var label = s.kT + (' · ' + ($author$project$Modern$Format$monthLong(month) + (' · ' + ($author$project$Modern$Format$int(n) + (' ' + metricName)))));
							var attrs = _List_fromArray(
								[
									$elm$html$Html$Attributes$class('heat-cell'),
									A2($elm$html$Html$Attributes$attribute, 'data-level', level),
									A2($elm$html$Html$Attributes$style, 'background', 'var(--heat-' + (level + ')')),
									$elm$html$Html$Attributes$title(label)
								]);
							var action = (metric === 2) ? $elm$core$Maybe$Nothing : A2(
								$elm$core$Maybe$map,
								function (go) {
									return go(
										{
											iF: $elm$core$Maybe$Just(month),
											cp: 0,
											kT: $elm$core$Maybe$Just(s.kT)
										});
								},
								nav.ag);
							if (!action.$) {
								var msg = action.a;
								return A2(
									$elm$html$Html$button,
									A2(
										$elm$core$List$cons,
										A2($elm$html$Html$Attributes$attribute, 'aria-label', label),
										A2(
											$elm$core$List$cons,
											$elm$html$Html$Events$onClick(msg),
											attrs)),
									_List_fromArray(
										[
											cell(n)
										]));
							} else {
								return A2(
									$elm$html$Html$span,
									A2(
										$elm$core$List$cons,
										$elm$html$Html$Attributes$class('static-heat'),
										attrs),
									_List_fromArray(
										[
											cell(n)
										]));
							}
						}),
					s.as.b1,
					values(s.as)));
		};
		var row = function (s) {
			return _List_fromArray(
				[
					A2(
					$author$project$Modern$Ui$action,
					s.kT,
					nav.bw(s.kT)),
					cell(
					$elm$core$List$length(s.aq)),
					cell(
					$elm$core$List$length(s.cJ)),
					cell(
					$elm$core$List$length(s.jC)),
					cell(s.cx),
					cell(s.ee),
					$elm$html$Html$text(
					$author$project$Modern$Format$signed(s.cx - s.ee)),
					$elm$html$Html$text(
					A2(
						$elm$core$Maybe$withDefault,
						'—',
						A2($elm$core$Maybe$map, $author$project$Modern$Format$days, s.c3))),
					A2($author$project$Modern$Chart$spark, 'var(--added)', s.as.cx)
				]);
		};
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2($author$project$Modern$Ui$heading, 'People', 'Choose a contributor to see their activity and pull requests.'),
					$author$project$Modern$Ui$grid(
					_List_fromArray(
						[
							A4(
							$author$project$Modern$Ui$card,
							12,
							'Team summary',
							'Monthly trend shows lines added by merged PRs',
							_List_fromArray(
								[
									A2(
									$elm$html$Html$label,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text('Sort by '),
											A2(
											$elm$html$Html$select,
											_List_fromArray(
												[
													$elm$html$Html$Events$onInput(
													function (s) {
														return setOrder(
															function () {
																switch (s) {
																	case 'Name':
																		return 1;
																	case 'Merged PRs':
																		return 2;
																	case 'Cycle':
																		return 3;
																	default:
																		return 0;
																}
															}());
													})
												]),
											A2(
												$elm$core$List$map,
												function (_v1) {
													var key = _v1.a;
													var label = _v1.b;
													return A2(
														$elm$html$Html$option,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$value(label),
																$elm$html$Html$Attributes$selected(
																_Utils_eq(key, order))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(label)
															]));
												},
												_List_fromArray(
													[
														_Utils_Tuple2(0, 'Lines added'),
														_Utils_Tuple2(1, 'Name'),
														_Utils_Tuple2(2, 'Merged PRs'),
														_Utils_Tuple2(3, 'Cycle')
													])))
										])),
									A2(
									$author$project$Modern$Ui$listTable,
									_List_fromArray(
										['Contributor', 'Merged', 'Closed', 'Open', 'Added', 'Removed', 'Net', 'Median cycle', 'Trend']),
									A2($elm$core$List$map, row, team))
								])),
							A4(
							$author$project$Modern$Ui$card,
							12,
							'Activity heatmap',
							function () {
								if (metric === 2) {
									return 'All states, by creation month.';
								} else {
									var _v2 = nav.ag;
									if (!_v2.$) {
										return 'Select a cell to inspect the merged PRs behind it.';
									} else {
										return 'Merged PRs, by completion month.';
									}
								}
							}(),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('seg')
										]),
									A2(
										$elm$core$List$map,
										function (_v3) {
											var key = _v3.a;
											var label = _v3.b;
											return A2(
												$elm$html$Html$button,
												_List_fromArray(
													[
														$elm$html$Html$Events$onClick(
														setMetric(key)),
														A2(
														$elm$html$Html$Attributes$attribute,
														'aria-pressed',
														_Utils_eq(key, metric) ? 'true' : 'false')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(label)
													]));
										},
										_List_fromArray(
											[
												_Utils_Tuple2(0, 'Merged PRs'),
												_Utils_Tuple2(1, 'Lines added'),
												_Utils_Tuple2(2, 'Opened PRs')
											]))),
									A2(
									$author$project$Modern$Ui$listTable,
									A2(
										$elm$core$List$cons,
										'Contributor',
										A2(
											$elm$core$List$map,
											$author$project$Modern$Format$monthLong,
											A2($author$project$Modern$Stats$monthsIn, filters, report))),
									A2($elm$core$List$map, heat, team))
								]))
						]))
				]));
	});
var $author$project$Modern$Activity$person = F4(
	function (nav, filters, report, user) {
		var s = A4($author$project$Modern$Stats$personStats, filters, report, report.bx, user);
		var metric = F3(
			function (l, v, foot) {
				return A4($author$project$Modern$Ui$metric, l, v, foot, $elm$core$Maybe$Nothing);
			});
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2($author$project$Modern$Ui$heading, user, 'Contributor detail · merged work in the selected period'),
					$author$project$Modern$Ui$kpis(
					_List_fromArray(
						[
							A3(
							metric,
							'Merged PRs',
							$author$project$Modern$Format$int(
								$elm$core$List$length(s.aq)),
							'Delivered'),
							A3(
							metric,
							'Lines added',
							$author$project$Modern$Format$int(s.cx),
							'Merged PRs'),
							A3(
							metric,
							'Lines removed',
							$author$project$Modern$Format$int(s.ee),
							'Merged PRs'),
							A3(
							metric,
							'Test share',
							A2(
								$elm$core$Maybe$withDefault,
								'—',
								A2($elm$core$Maybe$map, $author$project$Modern$Format$pct, s.ks)),
							'Of added lines')
						])),
					$author$project$Modern$Ui$grid(
					_List_fromArray(
						[
							A4(
							$author$project$Modern$Ui$card,
							6,
							'Monthly PR flow',
							A2($author$project$Modern$Activity$drillDescription, nav.ag, 'PR activity by month.'),
							_List_fromArray(
								[
									A3(
									$author$project$Modern$Activity$flow,
									nav.ag,
									$elm$core$Maybe$Just(user),
									s.as)
								])),
							A4(
							$author$project$Modern$Ui$card,
							6,
							'Monthly line changes',
							'Lines from merged PRs',
							_List_fromArray(
								[
									A4(
									$author$project$Modern$Activity$monthly,
									nav.ag,
									$elm$core$Maybe$Just(user),
									s.as.b1,
									_List_fromArray(
										[
											_Utils_Tuple3('Added', 'var(--added)', s.as.cx),
											_Utils_Tuple3('Removed', 'var(--removed)', s.as.ee)
										]))
								])),
							A4(
							$author$project$Modern$Ui$card,
							6,
							'Delivered line mix',
							'Production vs test lines, before weighting',
							_List_fromArray(
								[
									A2(
									$author$project$Modern$Chart$composition,
									'ct',
									A2(
										$elm$core$List$map,
										function (_v0) {
											var key = _v0.a;
											var label = _v0.b;
											var f = _v0.c;
											return A3(
												$author$project$Modern$Stats$Segment,
												key,
												label,
												A2($author$project$Modern$Stats$sumLines, f, s.aq));
										},
										_List_fromArray(
											[
												_Utils_Tuple3(
												'production',
												'Production',
												function ($) {
													return $.jR;
												}),
												_Utils_Tuple3(
												'test',
												'Test',
												function ($) {
													return $.kq;
												})
											])))
								])),
							A4(
							$author$project$Modern$Ui$card,
							6,
							'Weighted effort mix',
							'Merged PRs only',
							_List_fromArray(
								[
									A2(
									$author$project$Modern$Chart$composition,
									'nv',
									$author$project$Modern$Stats$noveltySegments(s.aq))
								])),
							A4(
							$author$project$Modern$Ui$card,
							12,
							'Pull requests',
							'PRs in the selected period.',
							_List_fromArray(
								[
									A2(
									$author$project$Modern$Ui$listTable,
									_List_fromArray(
										['Pull request', 'State', 'Added', 'Removed']),
									A2(
										$elm$core$List$map,
										function (p) {
											return _List_fromArray(
												[
													nav.b8(p),
													$elm$html$Html$text(
													$author$project$Modern$Data$prStateLabel(p.kh)),
													$elm$html$Html$text(
													$author$project$Modern$Format$int(p.cx)),
													$elm$html$Html$text(
													$author$project$Modern$Format$int(p.ee))
												]);
										},
										s.fa))
								]))
						]))
				]));
	});
var $elm$html$Html$li = _VirtualDom_node('li');
var $elm$html$Html$ul = _VirtualDom_node('ul');
var $author$project$Modern$Effort$noveltyFormula = F2(
	function (buckets, complexity) {
		var fmt = $author$project$Modern$Format$decimal(2);
		var exampleSize = 10;
		var effective = $elm$core$Basics$min(complexity.fK);
		var multiplier = F2(
			function (shape, configured) {
				return A2(
					$elm$html$Html$li,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$strong,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text(shape + ': ')
								])),
							$elm$html$Html$text(
							_Utils_ap(
								fmt(configured),
								(_Utils_cmp(
									effective(configured),
									configured) < 0) ? (' → ' + (fmt(
									effective(configured)) + ' (capped)')) : ''))
						]));
			});
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('scoring-equation')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$code,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('Novelty points = size units × novelty weight × min(shape multiplier, Cap)')
								]))
						])),
					A2(
					$elm$html$Html$p,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(
							'Cap (' + (fmt(complexity.fK) + ') limits each shape’s multiplier, not the total. Effective multipliers:'))
						])),
					A2(
					$elm$html$Html$ul,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('scoring-multipliers')
						]),
					_List_fromArray(
						[
							A2(multiplier, 'Plain', complexity.fM),
							A2(multiplier, 'Branching', complexity.fJ),
							A2(multiplier, 'Nested', complexity.fL)
						])),
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('scoring-example')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$strong,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('Live example — High novelty, Nested: ')
								])),
							$elm$html$Html$text(
							'10 size units × ' + (fmt(buckets.fr) + (' × ' + (fmt(
								effective(complexity.fL)) + (' = ' + (fmt(
								(exampleSize * buckets.fr) * effective(complexity.fL)) + ' points.'))))))
						]))
				]));
	});
var $author$project$Modern$Effort$addedPointsComparison = F4(
	function (weights, sliders, original, merged) {
		if ($elm$core$List$isEmpty(merged)) {
			return $elm$html$Html$text('');
		} else {
			var split = A3(
				$elm$core$List$foldl,
				F2(
					function (pr, running) {
						return {d0: running.d0 + pr.d0, jQ: running.jQ + pr.jQ, kp: running.kp + pr.kp};
					}),
				A3($author$project$Modern$Data$AddedPoints, 0, 0, 0),
				A2(
					$elm$core$List$filterMap,
					function ($) {
						return $.cy;
					},
					merged));
			var signedDecimal = F2(
				function (precision, amount) {
					return (amount > 0) ? ('+' + A2($author$project$Modern$Format$decimal, precision, amount)) : A2($author$project$Modern$Format$decimal, precision, amount);
				});
			var scanned = A2(
				$author$project$Modern$Stats$sumBy,
				function ($) {
					return $.e9;
				},
				A2(
					$elm$core$List$filterMap,
					$author$project$Modern$Data$breakdownOf,
					A2($author$project$Modern$Stats$ofState, 0, original)));
			var novelty = $elm$core$List$sum(
				A2($elm$core$List$filterMap, $author$project$Modern$Stats$points, merged));
			var adjusted = $author$project$Modern$Data$addedPointsTotal(split);
			var delta = adjusted - scanned;
			var changeLabel = _Utils_ap(
				A2(signedDecimal, 1, delta),
				(scanned > 0) ? (' (' + (A2(signedDecimal, 2, (100 * delta) / scanned) + '%)')) : '');
			return A4(
				$author$project$Modern$Ui$card,
				12,
				'What-if total · Preview only',
				'Scored merged PRs in the current filters. The original report score is unchanged.',
				_List_fromArray(
					[
						$author$project$Modern$Ui$kpis(
						_List_fromArray(
							[
								A4(
								$author$project$Modern$Ui$metric,
								'Original added points',
								A2($author$project$Modern$Format$decimal, 1, scanned),
								'From the scan',
								$elm$core$Maybe$Nothing),
								A4(
								$author$project$Modern$Ui$metric,
								'Adjusted added points',
								A2($author$project$Modern$Format$decimal, 1, adjusted),
								'With the current What-if weights',
								$elm$core$Maybe$Nothing),
								A4($author$project$Modern$Ui$metric, 'Change from scan', changeLabel, 'Adjusted minus original', $elm$core$Maybe$Nothing)
							])),
						$author$project$Modern$Ui$addedPointsCards(split),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('scoring-explanation')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h4,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('How the weights change the total')
									])),
								A2(
								$author$project$Modern$Effort$noveltyFormula,
								A2($author$project$WeightsPanel$effectiveBuckets, weights.fx, sliders),
								A2($author$project$WeightsPanel$effectiveComplexity, weights.cN, sliders)),
								A2(
								$elm$html$Html$p,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('Added Points sums the novelty buckets. Complexity changes how many points each bucket earns, not which bucket a change belongs to. A bucket’s share grows when it gains points faster than the total.')
									])),
								A2(
								$elm$html$Html$p,
								_List_Nil,
								_List_fromArray(
									[
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text('Adjusted Added Points: ')
											])),
										$elm$html$Html$text('live novelty points + Production/Test adjustment. The adjustment applies each factor’s change from 1.0 to its estimated share of the novelty points.')
									])),
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('scoring-equation')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$code,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												A2($author$project$Modern$Format$decimal, 1, novelty) + (' novelty points · ' + (A2(signedDecimal, 1, adjusted - novelty) + (' content adjustment → ' + (A2($author$project$Modern$Format$decimal, 1, adjusted) + ' adjusted points')))))
											]))
									]))
							]))
					]));
		}
	});
var $author$project$Modern$Stats$contentSegments = function (prs) {
	var total = function (f) {
		return A2(
			$author$project$Modern$Stats$sumBy,
			A2(
				$elm$core$Basics$composeR,
				$author$project$Modern$Data$breakdownOf,
				A2(
					$elm$core$Basics$composeR,
					$elm$core$Maybe$map(f),
					$elm$core$Maybe$withDefault(0))),
			prs);
	};
	return _List_fromArray(
		[
			A3(
			$author$project$Modern$Stats$Segment,
			'production',
			'Production',
			total(
				function ($) {
					return $.jS;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'test',
			'Test',
			total(
				function ($) {
					return $.kr;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'comment',
			'Comment',
			total(
				function ($) {
					return $.fH;
				})),
			A3(
			$author$project$Modern$Stats$Segment,
			'doc',
			'Doc',
			total(
				function ($) {
					return $.gh;
				}))
		]);
};
var $author$project$Modern$Effort$viewScores = F6(
	function (weights, sliders, open, inspect, original, scoped) {
		var partial = $elm$core$List$length(
			A2(
				$elm$core$List$filter,
				function (p) {
					return _Utils_eq(
						A2(
							$elm$core$Maybe$map,
							function ($) {
								return $.eA;
							},
							p.cu),
						$elm$core$Maybe$Just('partial'));
				},
				scoped));
		var merged = A2(
			$elm$core$List$filter,
			A2(
				$elm$core$Basics$composeR,
				$author$project$Modern$Data$breakdownOf,
				$elm$core$Basics$neq($elm$core$Maybe$Nothing)),
			A2($author$project$Modern$Stats$ofState, 0, scoped));
		var person = function (u) {
			return A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mix-person')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h4,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(u)
							])),
						A2(
						$author$project$Modern$Chart$composition,
						'nv',
						$author$project$Modern$Stats$noveltySegments(
							A2(
								$elm$core$List$filter,
								function (p) {
									return _Utils_eq(p.kT, u);
								},
								merged)))
					]));
		};
		var ranked = A2(
			$elm$core$List$sortBy,
			A2(
				$elm$core$Basics$composeR,
				$author$project$Modern$Stats$points,
				A2(
					$elm$core$Basics$composeR,
					$elm$core$Maybe$withDefault(0),
					$elm$core$Basics$negate)),
			merged);
		var users = $elm$core$Set$toList(
			$elm$core$Set$fromList(
				A2(
					$elm$core$List$map,
					function ($) {
						return $.kT;
					},
					merged)));
		var card = F3(
			function (label, value, note) {
				return A4($author$project$Modern$Ui$metric, label, value, note, $elm$core$Maybe$Nothing);
			});
		var bs = A2($elm$core$List$filterMap, $author$project$Modern$Data$breakdownOf, merged);
		var tally = function (f) {
			return A2($author$project$Modern$Stats$sumBy, f, bs);
		};
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2($author$project$Modern$Ui$heading, 'Effort', 'Weighted change points describe the shape of a diff. They are not hours or a measure of a person\'s productivity.'),
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('btn primary'),
							$elm$html$Html$Events$onClick(open)
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('What-if weights')
						])),
					$author$project$Modern$Ui$kpis(
					_List_fromArray(
						[
							A3(
							card,
							'Added points',
							A2(
								$author$project$Modern$Format$decimal,
								1,
								tally(
									function ($) {
										return $.e9;
									})),
							'Novelty buckets · scored merged PRs'),
							A3(
							card,
							'Removed points',
							A2(
								$author$project$Modern$Format$decimal,
								1,
								tally(
									function ($) {
										return $.jZ;
									})),
							'Scored merged PRs'),
							A3(
							card,
							'Moved lines',
							$author$project$Modern$Format$int(
								tally(
									function ($) {
										return $.i$;
									})),
							'Raw lines, not points'),
							A3(
							card,
							'Partial scores',
							$author$project$Modern$Format$int(partial),
							'All PR states in scope')
						])),
					A4($author$project$Modern$Effort$addedPointsComparison, weights, sliders, original, merged),
					$author$project$Modern$Ui$grid(
					_List_fromArray(
						[
							A4(
							$author$project$Modern$Ui$card,
							6,
							'Novelty mix',
							'Share of added points',
							_List_fromArray(
								[
									A2(
									$author$project$Modern$Chart$composition,
									'nv',
									$author$project$Modern$Stats$noveltySegments(merged))
								])),
							A4(
							$author$project$Modern$Ui$card,
							6,
							'Content mix',
							'Share of content-type points; traceability is separate.',
							_List_fromArray(
								[
									A2(
									$author$project$Modern$Chart$composition,
									'ct',
									$author$project$Modern$Stats$contentSegments(merged))
								])),
							A4(
							$author$project$Modern$Ui$card,
							12,
							'Composition by contributor',
							'Merged PRs only',
							A2($elm$core$List$map, person, users)),
							A4(
							$author$project$Modern$Ui$card,
							12,
							'Top merged PRs by points',
							'Select a PR for its files and score status.',
							_List_fromArray(
								[
									A2(
									$author$project$Modern$Ui$listTable,
									_List_fromArray(
										['Pull request', 'Contributor', 'Added points', 'Added lines']),
									A2(
										$elm$core$List$map,
										function (p) {
											return _List_fromArray(
												[
													A2(
													$author$project$Modern$Ui$action,
													'#' + ($elm$core$String$fromInt(p.bP) + (' ' + p.eK)),
													inspect(p)),
													$elm$html$Html$text(p.kT),
													$elm$html$Html$text(
													A2(
														$elm$core$Maybe$withDefault,
														'—',
														A2(
															$elm$core$Maybe$map,
															$author$project$Modern$Format$decimal(1),
															$author$project$Modern$Stats$points(p)))),
													$elm$html$Html$text(
													$author$project$Modern$Format$int(p.cx))
												]);
										},
										A2($elm$core$List$take, 15, ranked)))
								]))
						]))
				]));
	});
var $author$project$Modern$Effort$view = F6(
	function (weights, sliders, open, inspect, original, scoped) {
		return $elm$core$List$isEmpty(
			A2($elm$core$List$filterMap, $author$project$Modern$Data$breakdownOf, scoped)) ? A2($author$project$Modern$Ui$heading, 'Effort', 'No scored breakdowns in this selection. Change the filters or generate the report with --weighted-loc.') : A6($author$project$Modern$Effort$viewScores, weights, sliders, open, inspect, original, scoped);
	});
var $author$project$Modern$PullRequests$ByPoints = 2;
var $author$project$Modern$PullRequests$ByTitle = 3;
var $author$project$Modern$PullRequests$Largest = 1;
var $author$project$Modern$PullRequests$LineTypes = 1;
var $author$project$Modern$PullRequests$Weighted = 2;
var $author$project$Modern$PullRequests$bool = function (b) {
	return b ? 'true' : 'false';
};
var $author$project$Modern$PullRequests$sort = function (order) {
	switch (order) {
		case 0:
			return A2(
				$elm$core$Basics$composeR,
				$elm$core$List$sortBy(
					function (p) {
						return A2($elm$core$Maybe$withDefault, p.f9, p.a0);
					}),
				$elm$core$List$reverse);
		case 1:
			return $elm$core$List$sortBy(
				function (p) {
					return -(p.cx + p.ee);
				});
		case 2:
			return $elm$core$List$sortBy(
				A2(
					$elm$core$Basics$composeR,
					$author$project$Modern$Stats$points,
					A2(
						$elm$core$Basics$composeR,
						$elm$core$Maybe$withDefault(-1),
						$elm$core$Basics$negate)));
		default:
			return $elm$core$List$sortBy(
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.eK;
					},
					$elm$core$String$toLower));
	}
};
var $author$project$Modern$PullRequests$view = F3(
	function (ui, query, prs) {
		var tabState = function (tab) {
			switch (tab) {
				case 0:
					return 0;
				case 1:
					return 1;
				default:
					return 2;
			}
		};
		var refined = A2(
			$elm$core$List$filter,
			function (p) {
				return A2(
					$elm$core$Maybe$withDefault,
					true,
					A2(
						$elm$core$Maybe$map,
						$elm$core$Basics$eq(p.kT),
						query.kT)) && A2(
					$elm$core$Maybe$withDefault,
					true,
					A2(
						$elm$core$Maybe$map,
						$elm$core$Basics$eq(
							$author$project$Modern$Data$scopeMonth(p)),
						query.iF));
			},
			prs);
		var matches = function (p) {
			return A2(
				$elm$core$String$contains,
				$elm$core$String$toLower(ui.eq),
				$elm$core$String$toLower(
					A2(
						$elm$core$String$join,
						' ',
						_List_fromArray(
							[
								p.eK,
								p.kT,
								p.eg,
								'#' + $elm$core$String$fromInt(p.bP)
							]))));
		};
		var inTab = function (tab) {
			return A2(
				$author$project$Modern$Stats$ofState,
				tabState(tab),
				refined);
		};
		var rows = A2(
			$author$project$Modern$PullRequests$sort,
			ui.d$,
			A2(
				$elm$core$List$filter,
				matches,
				inTab(query.cp)));
		var tabs = A2(
			$elm$core$List$map,
			function (t) {
				return A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$Attributes$attribute,
							'aria-pressed',
							$author$project$Modern$PullRequests$bool(
								_Utils_eq(t, query.cp))),
							$elm$html$Html$Events$onClick(
							ui.b2(
								_Utils_update(
									query,
									{cp: t})))
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							$author$project$Modern$Data$prStateLabel(
								tabState(t))),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('badge')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(
									$author$project$Modern$Format$int(
										$elm$core$List$length(
											inTab(t))))
								]))
						]));
			},
			_List_fromArray(
				[0, 1, 2]));
		var columns = ((query.cp === 2) && (ui.cL === 2)) ? 0 : ui.cL;
		var labels = function () {
			switch (columns) {
				case 0:
					return _List_fromArray(
						['Date', 'Added', 'Removed', 'Net']);
				case 1:
					return _List_fromArray(
						['Production +', 'Test +', 'New files +', 'Modified files +']);
				default:
					return _List_fromArray(
						['Added points', 'Removed points', 'Score status']);
			}
		}();
		var choices = (query.cp === 2) ? _List_fromArray(
			[
				_Utils_Tuple2(0, 'Summary'),
				_Utils_Tuple2(1, 'Line types')
			]) : _List_fromArray(
			[
				_Utils_Tuple2(0, 'Summary'),
				_Utils_Tuple2(1, 'Line types'),
				_Utils_Tuple2(2, 'Weighted')
			]);
		var chip = F2(
			function (label, msg) {
				return A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('chip active'),
							$elm$html$Html$Events$onClick(msg)
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(label + ' ×')
						]));
			});
		var cells = function (p) {
			switch (columns) {
				case 0:
					return A2(
						$elm$core$List$map,
						$elm$html$Html$text,
						_List_fromArray(
							[
								$author$project$Modern$Format$date(
								A2($elm$core$Maybe$withDefault, p.f9, p.a0)),
								$author$project$Modern$Format$int(p.cx),
								$author$project$Modern$Format$int(p.ee),
								$author$project$Modern$Format$signed(p.cx - p.ee)
							]));
				case 1:
					return A2(
						$elm$core$List$map,
						function (f) {
							return $elm$html$Html$text(
								A2(
									$elm$core$Maybe$withDefault,
									'—',
									A2(
										$elm$core$Maybe$map,
										A2($elm$core$Basics$composeR, f, $author$project$Modern$Format$int),
										p.dA)));
						},
						_List_fromArray(
							[
								function ($) {
								return $.jR;
							},
								function ($) {
								return $.kq;
							},
								function ($) {
								return $.dR;
							},
								function ($) {
								return $.dI;
							}
							]));
				default:
					return A2(
						$elm$core$List$map,
						$elm$html$Html$text,
						_List_fromArray(
							[
								A2(
								$elm$core$Maybe$withDefault,
								'—',
								A2(
									$elm$core$Maybe$map,
									$author$project$Modern$Format$decimal(1),
									$author$project$Modern$Stats$points(p))),
								A2(
								$elm$core$Maybe$withDefault,
								'—',
								A2(
									$elm$core$Maybe$map,
									$author$project$Modern$Format$decimal(1),
									A2(
										$elm$core$Maybe$andThen,
										function ($) {
											return $.jL;
										},
										p.cu))),
								A2(
								$elm$core$Maybe$withDefault,
								'Not scored',
								A2(
									$elm$core$Maybe$map,
									function ($) {
										return $.eA;
									},
									p.cu))
							]));
			}
		};
		var row = function (p) {
			return A2(
				$elm$core$List$cons,
				A2(
					$author$project$Modern$Ui$action,
					'#' + ($elm$core$String$fromInt(p.bP) + (' ' + p.eK)),
					ui.hk(p)),
				A2(
					$elm$core$List$cons,
					$elm$html$Html$text(p.eg),
					A2(
						$elm$core$List$cons,
						$elm$html$Html$text(p.kT),
						cells(p))));
		};
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2($author$project$Modern$Ui$heading, 'Pull requests', 'One row per PR. Open a title for file-level evidence.'),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('card flush')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('tabs'),
									A2($elm$html$Html$Attributes$attribute, 'role', 'group'),
									A2($elm$html$Html$Attributes$attribute, 'aria-label', 'Pull request state')
								]),
							tabs),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('toolbar')
								]),
							_List_fromArray(
								[
									A3($author$project$Modern$Ui$search, 'Search title, ID, repo or person', ui.eq, ui.fC),
									A2(
									$elm$core$Maybe$withDefault,
									$elm$html$Html$text(''),
									A2(
										$elm$core$Maybe$map,
										function (u) {
											return A2(
												chip,
												u,
												ui.b2(
													_Utils_update(
														query,
														{kT: $elm$core$Maybe$Nothing})));
										},
										query.kT)),
									A2(
									$elm$core$Maybe$withDefault,
									$elm$html$Html$text(''),
									A2(
										$elm$core$Maybe$map,
										function (m) {
											return A2(
												chip,
												$author$project$Modern$Format$monthLong(m),
												ui.b2(
													_Utils_update(
														query,
														{iF: $elm$core$Maybe$Nothing})));
										},
										query.iF)),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('seg')
										]),
									A2(
										$elm$core$List$map,
										function (_v0) {
											var k = _v0.a;
											var l = _v0.b;
											return A2(
												$elm$html$Html$button,
												_List_fromArray(
													[
														$elm$html$Html$Events$onClick(
														ui.fA(k)),
														A2(
														$elm$html$Html$Attributes$attribute,
														'aria-pressed',
														$author$project$Modern$PullRequests$bool(
															_Utils_eq(k, columns)))
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(l)
													]));
										},
										choices)),
									A2(
									$elm$html$Html$label,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text('Sort '),
											A2(
											$elm$html$Html$select,
											_List_fromArray(
												[
													$elm$html$Html$Events$onInput(
													function (k) {
														return ui.fB(
															function () {
																switch (k) {
																	case 'size':
																		return 1;
																	case 'points':
																		return 2;
																	case 'title':
																		return 3;
																	default:
																		return 0;
																}
															}());
													})
												]),
											A2(
												$elm$core$List$map,
												function (_v2) {
													var key = _v2.a;
													var name = _v2.b;
													var order = _v2.c;
													return A2(
														$elm$html$Html$option,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$value(key),
																$elm$html$Html$Attributes$selected(
																_Utils_eq(ui.d$, order))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(name)
															]));
												},
												_List_fromArray(
													[
														_Utils_Tuple3('date', 'Latest first', 0),
														_Utils_Tuple3('size', 'Largest change', 1),
														_Utils_Tuple3('points', 'Added points', 2),
														_Utils_Tuple3('title', 'Title', 3)
													])))
										]))
								])),
							A2(
							$author$project$Modern$Ui$listTable,
							_Utils_ap(
								_List_fromArray(
									['Pull request', 'Repository', 'Contributor']),
								labels),
							A2($elm$core$List$map, row, rows))
						]))
				]));
	});
var $author$project$ReportApp$viewPage = F2(
	function (model, data) {
		var original = data.j$;
		var report = _Utils_update(
			original,
			{bx: model.av});
		var navigation = {
			da: $elm$core$Maybe$Just(
				$author$project$ReportApp$Navigate($author$project$Modern$Route$Effort)),
			bW: true,
			b$: $elm$core$Maybe$Just(
				$author$project$ReportApp$Navigate($author$project$Modern$Route$Modules)),
			dZ: $elm$core$Maybe$Nothing,
			d1: $author$project$ReportApp$Navigate($author$project$Modern$Route$People),
			bw: A2($elm$core$Basics$composeL, $author$project$ReportApp$Navigate, $author$project$Modern$Route$Person),
			b8: function (p) {
				return A2(
					$author$project$Modern$Ui$action,
					'#' + ($elm$core$String$fromInt(p.bP) + (' ' + p.eK)),
					$author$project$ReportApp$Inspect(p));
			},
			ag: $elm$core$Maybe$Just(
				A2($elm$core$Basics$composeL, $author$project$ReportApp$Navigate, $author$project$Modern$Route$PullRequests))
		};
		var _v0 = model.N;
		switch (_v0.$) {
			case 0:
				return A3($author$project$Modern$Activity$overview, navigation, model.V, report);
			case 1:
				return A7($author$project$Modern$Activity$people, navigation, model.bp, $author$project$ReportApp$Heat, model.bv, $author$project$ReportApp$SortPeople, model.V, report);
			case 2:
				var u = _v0.a;
				return A4($author$project$Modern$Activity$person, navigation, model.V, report, u);
			case 4:
				var query = _v0.a;
				return A3(
					$author$project$Modern$PullRequests$view,
					{
						fA: $author$project$ReportApp$SetColumns,
						fB: $author$project$ReportApp$SetOrder,
						fC: $author$project$ReportApp$SetSearch,
						cL: model.cL,
						hk: $author$project$ReportApp$Inspect,
						b2: A2($elm$core$Basics$composeL, $author$project$ReportApp$Navigate, $author$project$Modern$Route$PullRequests),
						d$: model.d$,
						eq: model.eq
					},
					query,
					A2($author$project$Modern$Stats$scoped, model.V, report.bx));
			case 3:
				return $author$project$Modern$Reference$modules(report);
			case 7:
				return A3($author$project$Modern$Reference$glossary, model.eq, $author$project$ReportApp$SetSearch, data);
			case 6:
				return A2($author$project$Modern$Reference$churn, model.V, report);
			default:
				return A6(
					$author$project$Modern$Effort$view,
					data.kZ,
					model.af,
					$author$project$ReportApp$WhatIf,
					$author$project$ReportApp$Inspect,
					A2($author$project$Modern$Stats$scoped, model.V, original.bx),
					A2($author$project$Modern$Stats$scoped, model.V, report.bx));
		}
	});
var $author$project$ReportApp$ShowMoreSource = {$: 15};
var $author$project$ReportApp$ToggleScoredLines = {$: 14};
var $elm$html$Html$details = _VirtualDom_node('details');
var $author$project$Modern$FileEvidence$forPr = F2(
	function (index, pr) {
		return A2(
			$elm$core$Maybe$withDefault,
			$elm$core$Dict$empty,
			A2(
				$elm$core$Maybe$andThen,
				$elm$core$Dict$get(pr),
				index));
	});
var $elm$html$Html$summary = _VirtualDom_node('summary');
var $author$project$Modern$SourceReview$Points = F2(
	function (scanned, live) {
		return {F: live, au: scanned};
	});
var $author$project$Modern$SourceReview$add = F2(
	function (a, b) {
		return A2($author$project$Modern$SourceReview$Points, a.au + b.au, a.F + b.F);
	});
var $elm$core$Dict$map = F2(
	function (func, dict) {
		if (dict.$ === -2) {
			return $elm$core$Dict$RBEmpty_elm_builtin;
		} else {
			var color = dict.a;
			var key = dict.b;
			var value = dict.c;
			var left = dict.d;
			var right = dict.e;
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				color,
				key,
				A2(func, key, value),
				A2($elm$core$Dict$map, func, left),
				A2($elm$core$Dict$map, func, right));
		}
	});
var $author$project$Modern$SourceReview$pointFor = F2(
	function (bucket, b) {
		switch (bucket) {
			case 'Formatting':
				return b.gQ;
			case 'Low':
				return b.hR;
			case 'MediumLow':
				return b.iv;
			case 'MediumHigh':
				return b.ib;
			case 'High':
				return b.ha;
			case 'Move':
				return b.iY;
			case 'Copy':
				return b.f5;
			case 'New':
				return b.jo;
			default:
				return 0;
		}
	});
var $elm$core$Dict$sizeHelp = F2(
	function (n, dict) {
		sizeHelp:
		while (true) {
			if (dict.$ === -2) {
				return n;
			} else {
				var left = dict.d;
				var right = dict.e;
				var $temp$n = A2($elm$core$Dict$sizeHelp, n + 1, right),
					$temp$dict = left;
				n = $temp$n;
				dict = $temp$dict;
				continue sizeHelp;
			}
		}
	});
var $elm$core$Dict$size = function (dict) {
	return A2($elm$core$Dict$sizeHelp, 0, dict);
};
var $author$project$Modern$SourceReview$units = function (range) {
	return (!range.e_) ? (range.ew * range.cN) : range.d3;
};
var $elm$core$Dict$values = function (dict) {
	return A3(
		$elm$core$Dict$foldr,
		F3(
			function (key, value, valueList) {
				return A2($elm$core$List$cons, value, valueList);
			}),
		_List_Nil,
		dict);
};
var $author$project$Modern$SourceReview$zero = A2($author$project$Modern$SourceReview$Points, 0, 0);
var $author$project$Modern$SourceReview$allocate = F4(
	function (original, live, ranges, files) {
		var totals = A3(
			$elm$core$List$foldl,
			function (range) {
				return A2(
					$elm$core$Dict$update,
					range.fp,
					A2(
						$elm$core$Basics$composeR,
						$elm$core$Maybe$withDefault(0),
						A2(
							$elm$core$Basics$composeR,
							$elm$core$Basics$add(
								$author$project$Modern$SourceReview$units(range)),
							$elm$core$Maybe$Just)));
			},
			$elm$core$Dict$empty,
			$elm$core$List$concat(
				$elm$core$Dict$values(ranges)));
		var allocateFile = F2(
			function (path, file) {
				var addedLines = $elm$core$Dict$fromList(
					A2(
						$elm$core$List$filterMap,
						function (line) {
							return (line.a5 === '+') ? A2(
								$elm$core$Maybe$map,
								function (n) {
									return _Utils_Tuple2(n, line.eO);
								},
								line.i6) : $elm$core$Maybe$Nothing;
						},
						file.cc));
				var place = F2(
					function (range, acc) {
						var candidates = (range.k_ || ((range.aT < 1) || (_Utils_cmp(
							range.bl - range.aT,
							$elm$core$Dict$size(addedLines)) > -1))) ? _List_Nil : A2(
							$elm$core$List$filterMap,
							function (n) {
								return A2(
									$elm$core$Maybe$map,
									$elm$core$Tuple$pair(n),
									A2($elm$core$Dict$get, n, addedLines));
							},
							A2($elm$core$List$range, range.aT, range.bl));
						var tokenCount = $elm$core$List$sum(
							A2($elm$core$List$map, $elm$core$Tuple$second, candidates));
						if ((!tokenCount) || (!_Utils_eq(
							$elm$core$List$length(candidates),
							(range.bl - range.aT) + 1))) {
							return acc;
						} else {
							var denominator = A2(
								$elm$core$Basics$max,
								A2(
									$elm$core$Maybe$withDefault,
									0,
									A2(
										$elm$core$Maybe$map,
										$author$project$Modern$SourceReview$pointFor(range.fp),
										$author$project$Modern$Data$breakdownOf(original))),
								A2(
									$elm$core$Maybe$withDefault,
									0,
									A2($elm$core$Dict$get, range.fp, totals)));
							var preview = (denominator > 0) ? (($author$project$Modern$SourceReview$units(range) / denominator) * A2(
								$elm$core$Maybe$withDefault,
								0,
								A2(
									$elm$core$Maybe$map,
									$author$project$Modern$SourceReview$pointFor(range.fp),
									$author$project$Modern$Data$breakdownOf(live)))) : 0;
							return A3(
								$elm$core$List$foldl,
								function (_v0) {
									var n = _v0.a;
									var count = _v0.b;
									if (count > 0) {
										var share = count / tokenCount;
										return A2(
											$elm$core$Dict$update,
											n,
											A2(
												$elm$core$Basics$composeR,
												$elm$core$Maybe$withDefault($author$project$Modern$SourceReview$zero),
												A2(
													$elm$core$Basics$composeR,
													$author$project$Modern$SourceReview$add(
														A2($author$project$Modern$SourceReview$Points, share * range.d3, share * preview)),
													$elm$core$Maybe$Just)));
									} else {
										return $elm$core$Basics$identity;
									}
								},
								acc,
								candidates);
						}
					});
				return {
					aQ: file.aQ,
					dA: A3(
						$elm$core$List$foldl,
						place,
						$elm$core$Dict$empty,
						A2(
							$elm$core$Maybe$withDefault,
							_List_Nil,
							A2($elm$core$Dict$get, path, ranges)))
				};
			});
		return A2($elm$core$Dict$map, allocateFile, files);
	});
var $author$project$Modern$SourceReview$allocatedLine = F2(
	function (points, line) {
		return (line.a5 === '+') ? A2(
			$elm$core$Maybe$andThen,
			function (n) {
				return A2($elm$core$Dict$get, n, points);
			},
			line.i6) : $elm$core$Maybe$Nothing;
	});
var $author$project$Modern$SourceReview$pointCells = function (points) {
	var delta = points.F - points.au;
	return A2(
		$elm$core$List$map,
		$elm$html$Html$text,
		_List_fromArray(
			[
				A2($author$project$Modern$Format$decimal, 3, points.au),
				A2($author$project$Modern$Format$decimal, 3, points.F),
				_Utils_ap(
				(delta >= 0.0005) ? '+' : '',
				A2($author$project$Modern$Format$decimal, 3, delta))
			]));
};
var $author$project$Modern$SourceReview$pointsRow = F2(
	function (label, points) {
		return A2(
			$elm$core$List$cons,
			$elm$html$Html$text(label),
			$author$project$Modern$SourceReview$pointCells(points));
	});
var $author$project$Modern$SourceReview$scaled = function (factor) {
	return $elm$core$Dict$map(
		F2(
			function (_v0, points) {
				return _Utils_update(
					points,
					{F: points.F * factor});
			}));
};
var $elm$core$List$repeatHelp = F3(
	function (result, n, value) {
		repeatHelp:
		while (true) {
			if (n <= 0) {
				return result;
			} else {
				var $temp$result = A2($elm$core$List$cons, value, result),
					$temp$n = n - 1,
					$temp$value = value;
				result = $temp$result;
				n = $temp$n;
				value = $temp$value;
				continue repeatHelp;
			}
		}
	});
var $elm$core$List$repeat = F2(
	function (n, value) {
		return A3($elm$core$List$repeatHelp, _List_Nil, n, value);
	});
var $author$project$Modern$SourceReview$sourceRow = F2(
	function (points, line) {
		var values = A2(
			$elm$core$Maybe$withDefault,
			A2(
				$elm$core$List$repeat,
				3,
				$elm$html$Html$text('—')),
			A2(
				$elm$core$Maybe$map,
				$author$project$Modern$SourceReview$pointCells,
				A2($author$project$Modern$SourceReview$allocatedLine, points, line)));
		var number = A2(
			$elm$core$Basics$composeR,
			$elm$core$Maybe$map(
				A2($elm$core$Basics$composeR, $author$project$Modern$Format$int, $elm$html$Html$text)),
			$elm$core$Maybe$withDefault(
				$elm$html$Html$text('')));
		var kindClass = function () {
			var _v0 = line.a5;
			switch (_v0) {
				case '+':
					return 'source-added';
				case '-':
					return 'source-removed';
				case '@':
					return 'source-hunk';
				default:
					return '';
			}
		}();
		return A2(
			$elm$core$List$cons,
			number(line.dY),
			A2(
				$elm$core$List$cons,
				number(line.i6),
				A2(
					$elm$core$List$cons,
					A2(
						$elm$html$Html$code,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class(kindClass)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								_Utils_ap(line.a5, line.ey))
							])),
					values)));
	});
var $author$project$Modern$SourceReview$total = A2(
	$elm$core$Basics$composeR,
	$elm$core$Dict$values,
	A2($elm$core$List$foldl, $author$project$Modern$SourceReview$add, $author$project$Modern$SourceReview$zero));
var $author$project$Modern$SourceReview$view = F3(
	function (model, toggle, more) {
		var prTotal = A2(
			$author$project$Modern$SourceReview$Points,
			A2(
				$elm$core$Maybe$withDefault,
				0,
				$author$project$Modern$Stats$points(model.bu)),
			A2(
				$elm$core$Maybe$withDefault,
				A2(
					$elm$core$Maybe$withDefault,
					0,
					$author$project$Modern$Stats$points(model.F)),
				A2($elm$core$Maybe$map, $author$project$Modern$Data$addedPointsTotal, model.F.cy)));
		var key = _Utils_Tuple2(model.bu.eg, model.bu.bP);
		var files = A2(
			$elm$core$Maybe$withDefault,
			$elm$core$Dict$empty,
			A2($elm$core$Dict$get, key, model.hi));
		var allocated = A4($author$project$Modern$SourceReview$allocate, model.bu, model.F, model.gm, files);
		var factor = F3(
			function (isTest, base, adjustedPart) {
				var eligible = $elm$core$List$sum(
					A2(
						$elm$core$List$map,
						A2(
							$elm$core$Basics$composeR,
							function ($) {
								return $.dA;
							},
							A2(
								$elm$core$Basics$composeR,
								$author$project$Modern$SourceReview$total,
								function ($) {
									return $.F;
								})),
						A2(
							$elm$core$List$filter,
							function (entry) {
								return _Utils_eq(entry.aQ, isTest);
							},
							$elm$core$Dict$values(allocated))));
				var denominator = A2($elm$core$Basics$max, base, eligible);
				return (denominator > 0) ? A2($elm$core$Basics$max, 0, 1 + ((adjustedPart - base) / denominator)) : 1;
			});
		var adjusted = A2(
			$elm$core$Maybe$withDefault,
			A3($author$project$Modern$Data$AddedPoints, 0, 0, 0),
			model.F.cy);
		var neutral = A2($elm$core$Maybe$withDefault, adjusted, model.i5.cy);
		var productionFactor = A3(factor, false, neutral.jQ, adjusted.jQ);
		var testFactor = A3(factor, true, neutral.kp, adjusted.kp);
		var preview = A2(
			$elm$core$Dict$map,
			F2(
				function (_v0, entry) {
					return A2(
						$author$project$Modern$SourceReview$scaled,
						entry.aQ ? testFactor : productionFactor,
						entry.dA);
				}),
			allocated);
		var mappedTotal = A3(
			$elm$core$List$foldl,
			$author$project$Modern$SourceReview$add,
			$author$project$Modern$SourceReview$zero,
			A2(
				$elm$core$List$map,
				$author$project$Modern$SourceReview$total,
				$elm$core$Dict$values(preview)));
		var pointsForFile = A2(
			$elm$core$Maybe$withDefault,
			$elm$core$Dict$empty,
			A2($elm$core$Dict$get, model.jI, preview));
		var fileTotal = $author$project$Modern$SourceReview$total(pointsForFile);
		var rows = A2(
			$elm$core$List$filter,
			function (line) {
				return (!model.ep) || A2(
					$elm$core$Maybe$withDefault,
					false,
					A2(
						$elm$core$Maybe$map,
						function (points) {
							return (points.au > 0) || (points.F > 0);
						},
						A2($author$project$Modern$SourceReview$allocatedLine, pointsForFile, line)));
			},
			A2(
				$elm$core$Maybe$withDefault,
				_List_Nil,
				A2(
					$elm$core$Maybe$map,
					function ($) {
						return $.cc;
					},
					A2($elm$core$Dict$get, model.jI, files))));
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('source-review')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$p,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text('Points are allocated from scored ranges by token count. Context and removed lines are shown for orientation, not charged Added Points. The preview uses the PR’s current weights; any points without line evidence are shown separately.')
						])),
					A2(
					$author$project$Modern$Ui$listTable,
					_List_fromArray(
						['Scope', 'Original', 'What-if', 'Change']),
					_List_fromArray(
						[
							A2($author$project$Modern$SourceReview$pointsRow, 'This file · attributed lines', fileTotal),
							A2($author$project$Modern$SourceReview$pointsRow, 'PR · all attributed lines', mappedTotal),
							A2(
							$author$project$Modern$SourceReview$pointsRow,
							'PR · not attributed to displayed source',
							A2($author$project$Modern$SourceReview$Points, prTotal.au - mappedTotal.au, prTotal.F - mappedTotal.F)),
							A2($author$project$Modern$SourceReview$pointsRow, 'PR · total', prTotal)
						])),
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('muted')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('The preview apportions Production/Test adjustments over available lines of that file type. Unmatched ranges, unavailable text and any remaining adjustments stay in the PR remainder.')
						])),
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('btn'),
							$elm$html$Html$Events$onClick(toggle),
							A2(
							$elm$html$Html$Attributes$attribute,
							'aria-pressed',
							model.ep ? 'true' : 'false')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Scored lines only')
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('source-diff')
						]),
					_List_fromArray(
						[
							A2(
							$author$project$Modern$Ui$listTable,
							_List_fromArray(
								['Old', 'New', 'Source', 'Original', 'What-if', 'Change']),
							A2(
								$elm$core$List$map,
								$author$project$Modern$SourceReview$sourceRow(pointsForFile),
								A2($elm$core$List$take, model.dz, rows)))
						])),
					(_Utils_cmp(
					$elm$core$List$length(rows),
					model.dz) > 0) ? A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('btn'),
							$elm$html$Html$Events$onClick(more)
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Show more lines')
						])) : $elm$html$Html$text('')
				]));
	});
var $author$project$ReportApp$viewSourceReview = F4(
	function (model, data, pr, path) {
		var panel = model.af;
		var original = A2($author$project$ReportApp$currentPr, data.j$.bx, pr);
		var factors = A2($author$project$WeightsPanel$effectiveContentFactors, data.kZ.bH, model.af);
		var neutral = ((factors.gt === 1) && (factors.gu === 1)) ? A2($author$project$ReportApp$currentPr, model.av, pr) : A2(
			$elm$core$Maybe$withDefault,
			original,
			$elm$core$List$head(
				A3(
					$author$project$Modern$Scoring$score,
					data.kZ,
					_Utils_update(
						panel,
						{
							dF: $elm$core$Maybe$Just(
								_Utils_update(
									factors,
									{gt: 1, gu: 1}))
						}),
					_List_fromArray(
						[original]))));
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('linklike'),
							$elm$html$Html$Events$onClick($author$project$ReportApp$BackToFiles)
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('← Back to PR files')
						])),
					A2(
					$elm$html$Html$h2,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$id('file-evidence-title'),
							$elm$html$Html$Attributes$tabindex(-1),
							$elm$html$Html$Attributes$class('file-evidence-title')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(path)
						])),
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('muted')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							pr.eg + (' #' + ($elm$core$String$fromInt(pr.bP) + (' · ' + pr.eK))))
						])),
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('btn primary'),
							$elm$html$Html$Events$onClick($author$project$ReportApp$WhatIf)
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('What-if weights')
						])),
					A3(
					$author$project$Modern$SourceReview$view,
					{
						gm: A2(
							$author$project$Modern$FileEvidence$forPr,
							data.gx,
							_Utils_Tuple2(pr.eg, pr.bP)),
						hi: data.ke,
						dz: model.aH,
						F: A2($author$project$ReportApp$currentPr, model.av, pr),
						i5: neutral,
						bu: original,
						jI: path,
						ep: model.ep
					},
					$author$project$ReportApp$ToggleScoredLines,
					$author$project$ReportApp$ShowMoreSource),
					A2(
					$elm$html$Html$details,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('source-range-details')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$summary,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('Original scoring ranges')
								])),
							A3(
							$author$project$Modern$FileEvidence$view,
							data.gx,
							_Utils_Tuple2(pr.eg, pr.bP),
							path)
						]))
				]));
	});
var $author$project$ReportApp$Adjust = function (a) {
	return {$: 20, a: a};
};
var $author$project$ReportApp$Forget = {$: 22};
var $author$project$ReportApp$Restore = {$: 23};
var $author$project$ReportApp$Save = {$: 21};
var $elm$html$Html$Attributes$disabled = $elm$html$Html$Attributes$boolProperty('disabled');
var $author$project$WeightsPanel$Reset = {$: 6};
var $author$project$WeightsPanel$SetCopyMatchThreshold = function (a) {
	return {$: 5, a: a};
};
var $author$project$WeightsPanel$SetMoveMatchThreshold = function (a) {
	return {$: 4, a: a};
};
var $author$project$WeightsPanel$classificationH3_ = function (canRescan) {
	return A2(
		$elm$html$Html$h3,
		_List_Nil,
		_List_fromArray(
			[
				$elm$html$Html$text(
				canRescan ? 'Adjust Classification Thresholds' : 'Adjust Classification Thresholds (dashboard only)')
			]));
};
var $author$project$WeightsPanel$complexityH3_ = A2(
	$elm$html$Html$h3,
	_List_Nil,
	_List_fromArray(
		[
			$elm$html$Html$text('Adjust Complexity Multiplier')
		]));
var $author$project$WeightsPanel$SetComplexity = function (a) {
	return {$: 2, a: a};
};
var $elm$html$Html$Attributes$max = $elm$html$Html$Attributes$stringProperty('max');
var $elm$html$Html$Attributes$min = $elm$html$Html$Attributes$stringProperty('min');
var $author$project$WeightsPanel$sliderMax = '5';
var $elm$html$Html$Attributes$step = function (n) {
	return A2($elm$html$Html$Attributes$stringProperty, 'step', n);
};
var $elm$core$String$toFloat = _String_toFloat;
var $author$project$WeightsPanel$complexitySliderRow = F4(
	function (current, label_, value, setter) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('weights-panel-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$label,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(label_)
						])),
					A2(
					$elm$html$Html$input,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$type_('range'),
							$elm$html$Html$Attributes$min('0'),
							$elm$html$Html$Attributes$max($author$project$WeightsPanel$sliderMax),
							$elm$html$Html$Attributes$step('0.05'),
							$elm$html$Html$Attributes$value(
							$elm$core$String$fromFloat(value)),
							$elm$html$Html$Events$onInput(
							function (s) {
								return $author$project$WeightsPanel$SetComplexity(
									A2(
										setter,
										current,
										A2(
											$elm$core$Maybe$withDefault,
											value,
											$elm$core$String$toFloat(s))));
							})
						]),
					_List_Nil),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('weights-panel-value')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							A2($myrho$elm_round$Round$round, 2, value))
						]))
				]));
	});
var $author$project$WeightsPanel$contentFactorWarning = function (factors) {
	return ((factors.gt !== 1.0) || (factors.gu !== 1.0)) ? _List_fromArray(
		[
			A2(
			$elm$html$Html$p,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('weights-panel-warning')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text('Production and Test Pts are scaled by these two factors and no longer sum to Added Points alongside Comment/Doc Pts -- that is the deliberate effect of tuning them away from 1.0, not a reconciliation bug.')
				]))
		]) : _List_Nil;
};
var $author$project$WeightsPanel$contentH3_ = A2(
	$elm$html$Html$h3,
	_List_Nil,
	_List_fromArray(
		[
			$elm$html$Html$text('Adjust Content-Type Factors')
		]));
var $author$project$WeightsPanel$SetContentFactors = function (a) {
	return {$: 3, a: a};
};
var $author$project$WeightsPanel$contentSliderRow = F4(
	function (current, label_, value, setter) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('weights-panel-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$label,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(label_)
						])),
					A2(
					$elm$html$Html$input,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$type_('range'),
							$elm$html$Html$Attributes$min('0'),
							$elm$html$Html$Attributes$max($author$project$WeightsPanel$sliderMax),
							$elm$html$Html$Attributes$step('0.05'),
							$elm$html$Html$Attributes$value(
							$elm$core$String$fromFloat(value)),
							$elm$html$Html$Events$onInput(
							function (s) {
								return $author$project$WeightsPanel$SetContentFactors(
									A2(
										setter,
										current,
										A2(
											$elm$core$Maybe$withDefault,
											value,
											$elm$core$String$toFloat(s))));
							})
						]),
					_List_Nil),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('weights-panel-value')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							A2($myrho$elm_round$Round$round, 2, value))
						]))
				]));
	});
var $author$project$WeightsPanel$effectiveCopyMatchThreshold = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.hw);
	});
var $author$project$WeightsPanel$effectiveMoveMatchThreshold = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.hx);
	});
var $author$project$WeightsPanel$h3_ = A2(
	$elm$html$Html$h3,
	_List_Nil,
	_List_fromArray(
		[
			$elm$html$Html$text('Adjust Novelty Bucket Weights')
		]));
var $author$project$WeightsPanel$classificationDisabledTooltip = 'Changes which bucket a line lands in, or whether a block counts as moved/copied -- this needs a real rescan, which only the dashboard (not this static report) can do. Open this PR from the dashboard to use it.';
var $author$project$WeightsPanel$disabledTitleAttrs = function (canRescan) {
	return canRescan ? _List_Nil : _List_fromArray(
		[
			$elm$html$Html$Attributes$title($author$project$WeightsPanel$classificationDisabledTooltip)
		]);
};
var $author$project$WeightsPanel$matchThresholdSliderRow = F4(
	function (canRescan, label_, value, toMsg) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('weights-panel-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$label,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(label_)
						])),
					A2(
					$elm$html$Html$input,
					_Utils_ap(
						_List_fromArray(
							[
								$elm$html$Html$Attributes$type_('range'),
								$elm$html$Html$Attributes$min('0'),
								$elm$html$Html$Attributes$max('1'),
								$elm$html$Html$Attributes$step('0.01'),
								$elm$html$Html$Attributes$value(
								$elm$core$String$fromFloat(value)),
								$elm$html$Html$Attributes$disabled(!canRescan),
								$elm$html$Html$Events$onInput(
								function (s) {
									return toMsg(
										A2(
											$elm$core$Maybe$withDefault,
											value,
											$elm$core$String$toFloat(s)));
								})
							]),
						$author$project$WeightsPanel$disabledTitleAttrs(canRescan)),
					_List_Nil),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('weights-panel-value')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							A2($myrho$elm_round$Round$round, 2, value))
						]))
				]));
	});
var $author$project$WeightsPanel$SetBuckets = function (a) {
	return {$: 0, a: a};
};
var $author$project$WeightsPanel$sliderRow = F4(
	function (current, label_, value, setter) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('weights-panel-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$label,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(label_)
						])),
					A2(
					$elm$html$Html$input,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$type_('range'),
							$elm$html$Html$Attributes$min('0'),
							$elm$html$Html$Attributes$max($author$project$WeightsPanel$sliderMax),
							$elm$html$Html$Attributes$step('0.05'),
							$elm$html$Html$Attributes$value(
							$elm$core$String$fromFloat(value)),
							$elm$html$Html$Events$onInput(
							function (s) {
								return $author$project$WeightsPanel$SetBuckets(
									A2(
										setter,
										current,
										A2(
											$elm$core$Maybe$withDefault,
											value,
											$elm$core$String$toFloat(s))));
							})
						]),
					_List_Nil),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('weights-panel-value')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							A2($myrho$elm_round$Round$round, 2, value))
						]))
				]));
	});
var $author$project$WeightsPanel$thresholdSliderRow = F5(
	function (canRescan, current, label_, value, setter) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('weights-panel-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$label,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(label_)
						])),
					A2(
					$elm$html$Html$input,
					_Utils_ap(
						_List_fromArray(
							[
								$elm$html$Html$Attributes$type_('range'),
								$elm$html$Html$Attributes$min('0'),
								$elm$html$Html$Attributes$max($author$project$WeightsPanel$sliderMax),
								$elm$html$Html$Attributes$step('0.05'),
								$elm$html$Html$Attributes$value(
								$elm$core$String$fromFloat(value)),
								$elm$html$Html$Attributes$disabled(!canRescan),
								$elm$html$Html$Events$onInput(
								function (s) {
									return $author$project$WeightsPanel$SetBuckets(
										A2(
											setter,
											current,
											A2(
												$elm$core$Maybe$withDefault,
												value,
												$elm$core$String$toFloat(s))));
								})
							]),
						$author$project$WeightsPanel$disabledTitleAttrs(canRescan)),
					_List_Nil),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('weights-panel-value')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							A2($myrho$elm_round$Round$round, 2, value))
						]))
				]));
	});
var $author$project$WeightsPanel$traceabilityH3_ = A2(
	$elm$html$Html$h3,
	_List_Nil,
	_List_fromArray(
		[
			$elm$html$Html$text('Adjust Traceability Weight')
		]));
var $author$project$WeightsPanel$SetTraceabilityWeight = function (a) {
	return {$: 1, a: a};
};
var $author$project$WeightsPanel$traceabilitySliderRow = function (value) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('weights-panel-row')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$label,
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text('Traceability Weight')
					])),
				A2(
				$elm$html$Html$input,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$type_('range'),
						$elm$html$Html$Attributes$min('0'),
						$elm$html$Html$Attributes$max($author$project$WeightsPanel$sliderMax),
						$elm$html$Html$Attributes$step('0.05'),
						$elm$html$Html$Attributes$value(
						$elm$core$String$fromFloat(value)),
						$elm$html$Html$Events$onInput(
						function (s) {
							return $author$project$WeightsPanel$SetTraceabilityWeight(
								A2(
									$elm$core$Maybe$withDefault,
									value,
									$elm$core$String$toFloat(s)));
						})
					]),
				_List_Nil),
				A2(
				$elm$html$Html$span,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('weights-panel-value')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						A2($myrho$elm_round$Round$round, 2, value))
					]))
			]));
};
var $author$project$WeightsPanel$view = F9(
	function (reportDefaults, reportDefaultComplexity, reportDefaultContentFactors, reportDefaultTraceabilityWeight, reportDefaultMoveMatchThreshold, reportDefaultCopyMatchThreshold, showCopy, canRescan, state) {
		var currentTraceabilityWeight = A2($author$project$WeightsPanel$effectiveTraceabilityWeight, reportDefaultTraceabilityWeight, state);
		var currentMoveMatchThreshold = A2($author$project$WeightsPanel$effectiveMoveMatchThreshold, reportDefaultMoveMatchThreshold, state);
		var currentCopyMatchThreshold = A2($author$project$WeightsPanel$effectiveCopyMatchThreshold, reportDefaultCopyMatchThreshold, state);
		var currentContentFactors = A2($author$project$WeightsPanel$effectiveContentFactors, reportDefaultContentFactors, state);
		var currentComplexity = A2($author$project$WeightsPanel$effectiveComplexity, reportDefaultComplexity, state);
		var current = A2($author$project$WeightsPanel$effectiveBuckets, reportDefaults, state);
		var rows = _Utils_ap(
			_List_fromArray(
				[
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Formatting',
					current.fq,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{fq: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Low',
					current.fs,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{fs: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Medium-Low',
					current.fu,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{fu: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Medium-High',
					current.ft,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{ft: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'High',
					current.fr,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{fr: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Move',
					current.fv,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{fv: v});
						}))
				]),
			_Utils_ap(
				showCopy ? _List_fromArray(
					[
						A4(
						$author$project$WeightsPanel$sliderRow,
						current,
						'Copy',
						current.cH,
						F2(
							function (c, v) {
								return _Utils_update(
									c,
									{cH: v});
							}))
					]) : _List_Nil,
				_List_fromArray(
					[
						A4(
						$author$project$WeightsPanel$sliderRow,
						current,
						'New',
						current.fw,
						F2(
							function (c, v) {
								return _Utils_update(
									c,
									{fw: v});
							}))
					])));
		var contentRows = _Utils_ap(
			_List_fromArray(
				[
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Production',
					currentContentFactors.gt,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gt: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Test',
					currentContentFactors.gu,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gu: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Comment',
					currentContentFactors.gr,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gr: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Doc',
					currentContentFactors.gs,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gs: v});
						}))
				]),
			$author$project$WeightsPanel$contentFactorWarning(currentContentFactors));
		var complexityRows = _List_fromArray(
			[
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Plain',
				currentComplexity.fM,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fM: v});
					})),
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Branching',
				currentComplexity.fJ,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fJ: v});
					})),
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Nested',
				currentComplexity.fL,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fL: v});
					})),
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Cap',
				currentComplexity.fK,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fK: v});
					}))
			]);
		var classificationRows = _List_fromArray(
			[
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Low / Medium-Low cutoff',
				current.kt,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{kt: v});
					})),
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Medium-Low / Medium-High cutoff',
				current.ku,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{ku: v});
					})),
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Medium-High / High cutoff',
				current.eJ,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{eJ: v});
					})),
				A4($author$project$WeightsPanel$matchThresholdSliderRow, canRescan, 'Move match threshold', currentMoveMatchThreshold, $author$project$WeightsPanel$SetMoveMatchThreshold),
				A4($author$project$WeightsPanel$matchThresholdSliderRow, canRescan, 'Copy match threshold', currentCopyMatchThreshold, $author$project$WeightsPanel$SetCopyMatchThreshold)
			]);
		var adjusted = (!_Utils_eq(state.dD, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.dG, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.dE, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.dF, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.hx, $elm$core$Maybe$Nothing)) || (!_Utils_eq(state.hw, $elm$core$Maybe$Nothing))))));
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('weights-panel')
				]),
			A2(
				$elm$core$List$cons,
				$author$project$WeightsPanel$h3_,
				A2(
					$elm$core$List$cons,
					A2(
						$elm$html$Html$p,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(
								canRescan ? 'Preview supported weight changes in this table. Apply rescans the loaded PRs, including any classification changes. Saving server defaults is a separate action.' : 'Drag to recompute the tables, GRAND TOTAL rows, and charts below instantly. Session-only -- this never changes the report file, and resets if you reload the page.')
							])),
					_Utils_ap(
						rows,
						_Utils_ap(
							A2(
								$elm$core$List$cons,
								$author$project$WeightsPanel$traceabilityH3_,
								A2(
									$elm$core$List$cons,
									$author$project$WeightsPanel$traceabilitySliderRow(currentTraceabilityWeight),
									_List_Nil)),
							_Utils_ap(
								A2($elm$core$List$cons, $author$project$WeightsPanel$complexityH3_, complexityRows),
								_Utils_ap(
									A2($elm$core$List$cons, $author$project$WeightsPanel$contentH3_, contentRows),
									_Utils_ap(
										A2(
											$elm$core$List$cons,
											$author$project$WeightsPanel$classificationH3_(canRescan),
											classificationRows),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$button,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$type_('button'),
														$elm$html$Html$Attributes$disabled(!adjusted),
														$elm$html$Html$Events$onClick($author$project$WeightsPanel$Reset)
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														canRescan ? 'Reset to server defaults' : 'Reset to report defaults')
													]))
											])))))))));
	});
var $author$project$Modern$Effort$panel = F8(
	function (w, state, copied, saved, change, save, restore, forget) {
		return _List_fromArray(
			[
				A2(
				$elm$html$Html$p,
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text('Saving remembers your slider values, not the calculated points. When these defaults load, the viewer recalculates the preview from the opened report. Saved values do not change future scans or generated scores. Detection settings require a new scan.')
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('drawer-actions')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('btn primary'),
								$elm$html$Html$Events$onClick(save)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Save as my defaults')
							])),
						A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('btn'),
								$elm$html$Html$Attributes$disabled(!saved),
								$elm$html$Html$Events$onClick(restore)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Restore my defaults')
							])),
						A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('btn'),
								$elm$html$Html$Attributes$disabled(!saved),
								$elm$html$Html$Events$onClick(forget)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Forget saved defaults')
							]))
					])),
				A2(
				$elm$html$Html$map,
				change,
				A9($author$project$WeightsPanel$view, w.fx, w.cN, w.bH, w.kK.kO, w.dM.dN, w.cO.cR, copied, false, state))
			]);
	});
var $author$project$ReportApp$weightsDock = F2(
	function (model, data) {
		var hasCopiedLines = A2(
			$elm$core$List$any,
			A2(
				$elm$core$Basics$composeR,
				$author$project$Modern$Data$breakdownOf,
				A2(
					$elm$core$Basics$composeR,
					$elm$core$Maybe$map(
						function (b) {
							return b.fP > 0;
						}),
					$elm$core$Maybe$withDefault(false))),
			model.av);
		return A2(
			$elm$html$Html$aside,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('weights-dock'),
					A2($elm$html$Html$Attributes$attribute, 'aria-labelledby', 'panel-title')
				]),
			A2(
				$author$project$ReportApp$panelContents,
				'What-if weights',
				A2(
					$elm$core$List$cons,
					A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								A2($elm$html$Html$Attributes$attribute, 'role', 'status'),
								$elm$html$Html$Attributes$class('storage-note')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(model.aU)
							])),
					A8(
						$author$project$Modern$Effort$panel,
						data.kZ,
						model.af,
						hasCopiedLines,
						!_Utils_eq(model.a9, $elm$core$Maybe$Nothing),
						$author$project$ReportApp$Adjust,
						$author$project$ReportApp$Save,
						$author$project$ReportApp$Restore,
						$author$project$ReportApp$Forget))));
	});
var $author$project$ReportApp$viewShell = F2(
	function (model, data) {
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A3(
					$author$project$Modern$Shell$view,
					{
						bG: model.ba,
						dj: A2($author$project$ReportApp$navGroups, model.N, data.j$),
						dQ: 'Report sections',
						eE: A2($elm$core$String$join, ', ', data.j$.eh),
						eI: model.eI,
						eK: 'LOC Report',
						eM: $author$project$ReportApp$ToggleSidebar,
						eN: $author$project$ReportApp$ToggleTheme
					},
					function () {
						var _v0 = model.x;
						if ((!_v0.$) && (!_v0.a.$)) {
							var _v1 = _v0.a;
							return _List_fromArray(
								[
									A2($elm$html$Html$Attributes$attribute, 'inert', '')
								]);
						} else {
							return _List_Nil;
						}
					}(),
					{
						e7: A2($author$project$Modern$Scoring$isCustom, data.kZ, model.af) ? _List_fromArray(
							[
								A2(
								$elm$html$Html$button,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('chip warn'),
										$elm$html$Html$Events$onClick($author$project$ReportApp$WhatIf)
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Custom weights')
									]))
							]) : _List_Nil,
						fl: A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$classList(
									_List_fromArray(
										[
											_Utils_Tuple2('report-layout', true),
											_Utils_Tuple2(
											'with-weights',
											_Utils_eq(
												model.x,
												$elm$core$Maybe$Just($author$project$ReportApp$Weights)))
										]))
								]),
							_List_fromArray(
								[
									function () {
									var _v2 = model.x;
									if ((!_v2.$) && (_v2.a.$ === 1)) {
										var _v3 = _v2.a;
										return A2($author$project$ReportApp$weightsDock, model, data);
									} else {
										return $elm$html$Html$text('');
									}
								}(),
									A2(
									$elm$html$Html$main_,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('main'),
											$elm$html$Html$Attributes$id('report-page'),
											$elm$html$Html$Attributes$tabindex(-1)
										]),
									function () {
										var _v4 = model.ai;
										if (!_v4.$) {
											var _v5 = _v4.a;
											var pr = _v5.a;
											var path = _v5.b;
											return _List_fromArray(
												[
													A4($author$project$ReportApp$viewSourceReview, model, data, pr, path)
												]);
										} else {
											return _List_fromArray(
												[
													$author$project$ReportApp$viewBack(model),
													A2($author$project$ReportApp$viewPage, model, data)
												]);
										}
									}())
								])),
						fO: A3($author$project$Modern$Filters$view, $author$project$ReportApp$Filter, model.V, data.j$)
					}),
					function () {
					var _v6 = model.x;
					if ((!_v6.$) && (!_v6.a.$)) {
						var _v7 = _v6.a;
						var pr = _v7.a;
						var selected = _v7.b;
						return A2(
							$author$project$ReportApp$drawerView,
							pr.eK,
							function () {
								if (selected.$ === 1) {
									return A4(
										$author$project$Modern$PullRequests$drawer,
										pr,
										model.a4,
										$author$project$ReportApp$FileSearch,
										A2($elm$core$Basics$composeL, $author$project$ReportApp$SelectFile, $elm$core$Maybe$Just));
								} else {
									var path = selected.a;
									return _List_fromArray(
										[
											A2(
											$elm$html$Html$button,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('linklike'),
													$elm$html$Html$Events$onClick(
													$author$project$ReportApp$SelectFile($elm$core$Maybe$Nothing))
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('← Back to PR files')
												])),
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$id('file-evidence-title'),
													$elm$html$Html$Attributes$tabindex(-1),
													$elm$html$Html$Attributes$class('file-evidence-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(path)
												])),
											A3(
											$author$project$Modern$FileEvidence$view,
											data.gx,
											_Utils_Tuple2(pr.eg, pr.bP),
											path)
										]);
								}
							}());
					} else {
						return $elm$html$Html$text('');
					}
				}()
				]));
	});
var $author$project$ReportApp$view = function (model) {
	return A2(
		$author$project$Modern$Shell$root,
		model.eI,
		_List_fromArray(
			[
				function () {
				var _v0 = model.aN;
				if (!_v0.$) {
					var data = _v0.a;
					return A2($author$project$ReportApp$viewShell, model, data);
				} else {
					var error = _v0.a;
					return $author$project$ReportApp$viewFatal(error);
				}
			}()
			]));
};
var $author$project$ReportApp$main = $elm$browser$Browser$element(
	{
		hj: $author$project$ReportApp$init,
		kl: function (m) {
			return $elm$core$Platform$Sub$batch(
				_List_fromArray(
					[
						$author$project$ReportApp$keyboard(m),
						$author$project$ReportApp$storageResult($author$project$ReportApp$Stored)
					]));
		},
		kR: $author$project$ReportApp$update,
		kV: $author$project$ReportApp$view
	});
_Platform_export({'ReportApp':{'init':$author$project$ReportApp$main(
	A2(
		$elm$json$Json$Decode$andThen,
		function (systemDark) {
			return A2(
				$elm$json$Json$Decode$andThen,
				function (savedWeights) {
					return A2(
						$elm$json$Json$Decode$andThen,
						function (savedTheme) {
							return A2(
								$elm$json$Json$Decode$andThen,
								function (pageData) {
									return $elm$json$Json$Decode$succeed(
										{b7: pageData, cd: savedTheme, ce: savedWeights, co: systemDark});
								},
								A2($elm$json$Json$Decode$field, 'pageData', $elm$json$Json$Decode$string));
						},
						A2(
							$elm$json$Json$Decode$field,
							'savedTheme',
							$elm$json$Json$Decode$oneOf(
								_List_fromArray(
									[
										$elm$json$Json$Decode$null($elm$core$Maybe$Nothing),
										A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, $elm$json$Json$Decode$string)
									]))));
				},
				A2(
					$elm$json$Json$Decode$field,
					'savedWeights',
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								$elm$json$Json$Decode$null($elm$core$Maybe$Nothing),
								A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, $elm$json$Json$Decode$string)
							]))));
		},
		A2($elm$json$Json$Decode$field, 'systemDark', $elm$json$Json$Decode$bool)))(0)}});}(this));