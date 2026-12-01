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
	if (region.dc.bw === region.dS.bw)
	{
		return 'on line ' + region.dc.bw;
	}
	return 'on lines ' + region.dc.bw + ' through ' + region.dS.bw;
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
		impl.hf,
		impl.kE,
		impl.kc,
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
		iq: func(record.iq),
		kb: record.kb,
		jH: record.jH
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
		var message = !tag ? value : tag < 3 ? value.a : value.iq;
		var stopPropagation = tag == 1 ? value.b : tag == 3 && value.kb;
		var currentEventNode = (
			stopPropagation && event.stopPropagation(),
			(tag == 2 ? value.b : tag == 3 && value.jH) && event.preventDefault(),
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
		impl.hf,
		impl.kE,
		impl.kc,
		function(sendToApp, initialModel) {
			var view = impl.kI;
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
		impl.hf,
		impl.kE,
		impl.kc,
		function(sendToApp, initialModel) {
			var divertHrefToApp = impl.c5 && impl.c5(sendToApp)
			var view = impl.kI;
			var title = _VirtualDom_doc.title;
			var bodyNode = _VirtualDom_doc.body;
			var currNode = _VirtualDom_virtualize(bodyNode);
			return _Browser_makeAnimator(initialModel, function(model)
			{
				_VirtualDom_divertHrefToApp = divertHrefToApp;
				var doc = view(model);
				var nextNode = _VirtualDom_node('body')(_List_Nil)(doc.fk);
				var patches = _VirtualDom_diff(currNode, nextNode);
				bodyNode = _VirtualDom_applyPatches(bodyNode, currNode, patches, sendToApp);
				currNode = nextNode;
				_VirtualDom_divertHrefToApp = 0;
				(title !== doc.ay) && (_VirtualDom_doc.title = title = doc.ay);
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
	var onUrlChange = impl.jo;
	var onUrlRequest = impl.jp;
	var key = function() { key.a(onUrlChange(_Browser_getUrl())); };

	return _Browser_document({
		c5: function(sendToApp)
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
							&& curr.ey === next.ey
							&& curr.d3 === next.d3
							&& curr.eu.a === next.eu.a
						)
							? $elm$browser$Browser$Internal(next)
							: $elm$browser$Browser$External(href)
					));
				}
			});
		},
		hf: function(flags)
		{
			return A3(impl.hf, flags, _Browser_getUrl(), key);
		},
		kI: impl.kI,
		kE: impl.kE,
		kc: impl.kc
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
		? { gN: 'hidden', fz: 'visibilitychange' }
		:
	(typeof _VirtualDom_doc.mozHidden !== 'undefined')
		? { gN: 'mozHidden', fz: 'mozvisibilitychange' }
		:
	(typeof _VirtualDom_doc.msHidden !== 'undefined')
		? { gN: 'msHidden', fz: 'msvisibilitychange' }
		:
	(typeof _VirtualDom_doc.webkitHidden !== 'undefined')
		? { gN: 'webkitHidden', fz: 'webkitvisibilitychange' }
		: { gN: 'hidden', fz: 'visibilitychange' };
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
		eG: _Browser_getScene(),
		bQ: {
			e4: _Browser_window.pageXOffset,
			ck: _Browser_window.pageYOffset,
			kM: _Browser_doc.documentElement.clientWidth,
			d1: _Browser_doc.documentElement.clientHeight
		}
	};
}

function _Browser_getScene()
{
	var body = _Browser_doc.body;
	var elem = _Browser_doc.documentElement;
	return {
		kM: Math.max(body.scrollWidth, body.offsetWidth, elem.scrollWidth, elem.offsetWidth, elem.clientWidth),
		d1: Math.max(body.scrollHeight, body.offsetHeight, elem.scrollHeight, elem.offsetHeight, elem.clientHeight)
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
			eG: {
				kM: node.scrollWidth,
				d1: node.scrollHeight
			},
			bQ: {
				e4: node.scrollLeft,
				ck: node.scrollTop,
				kM: node.clientWidth,
				d1: node.clientHeight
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
			eG: _Browser_getScene(),
			bQ: {
				e4: x,
				ck: y,
				kM: _Browser_doc.documentElement.clientWidth,
				d1: _Browser_doc.documentElement.clientHeight
			},
			b0: {
				e4: x + rect.left,
				ck: y + rect.top,
				kM: rect.width,
				d1: rect.height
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
var $elm$core$Maybe$Just = function (a) {
	return {$: 0, a: a};
};
var $elm$core$Maybe$Nothing = {$: 1};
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
		if (!builder.t) {
			return A4(
				$elm$core$Array$Array_elm_builtin,
				$elm$core$Elm$JsArray$length(builder.B),
				$elm$core$Array$shiftStep,
				$elm$core$Elm$JsArray$empty,
				builder.B);
		} else {
			var treeLen = builder.t * $elm$core$Array$branchFactor;
			var depth = $elm$core$Basics$floor(
				A2($elm$core$Basics$logBase, $elm$core$Array$branchFactor, treeLen - 1));
			var correctNodeList = reverseNodeList ? $elm$core$List$reverse(builder.C) : builder.C;
			var tree = A2($elm$core$Array$treeFromBuilder, correctNodeList, builder.t);
			return A4(
				$elm$core$Array$Array_elm_builtin,
				$elm$core$Elm$JsArray$length(builder.B) + treeLen,
				A2($elm$core$Basics$max, 5, depth * $elm$core$Array$shiftStep),
				tree,
				builder.B);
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
					{C: nodeList, t: (len / $elm$core$Array$branchFactor) | 0, B: tail});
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
		return {dX: fragment, d3: host, jw: path, eu: port_, ey: protocol, ez: query};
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
var $elm$json$Json$Decode$decodeString = _Json_runOnString;
var $author$project$Legend$Legends = F6(
	function (delivered, module_, locVelocity, churn, weightedBreakdown, reportAndOpenPrs) {
		return {dv: churn, f9: delivered, ho: locVelocity, iv: module_, jU: reportAndOpenPrs, kK: weightedBreakdown};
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
var $author$project$Decode$decodeLegends = function (json) {
	return A2($elm$json$Json$Decode$decodeString, $author$project$Legend$decoder, json);
};
var $author$project$Notices$Notices = F2(
	function (weightedLoc, weightedBreakdownOrientation) {
		return {kL: weightedBreakdownOrientation, e2: weightedLoc};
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
var $author$project$Decode$decodeNotices = function (json) {
	return A2($elm$json$Json$Decode$decodeString, $author$project$Notices$decoder, json);
};
var $author$project$Generated$Types$EffortWeights = F7(
	function (buckets, moveDetect, crossPrMove, copyDetect, complexity, content, traceability) {
		return {fx: buckets, dw: complexity, cl: content, dx: copyDetect, dH: crossPrMove, ek: moveDetect, kx: traceability};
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
											return {dt: bucketCopy, fq: bucketFormatting, fr: bucketHigh, fs: bucketLow, ft: bucketMediumHigh, fu: bucketMediumLow, fv: bucketMove, fw: bucketNew, kh: thresholdLow, eU: thresholdMediumHigh, ki: thresholdMediumLow};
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
var $elm$json$Json$Decode$float = _Json_decodeFloat;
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
		return {fG: complexityBranch, fH: complexityCap, fI: complexityNested, fJ: complexityPlain, kt: tokensPerUnit};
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
		return {gj: factorBlank, gk: factorComment, gl: factorDoc, gm: factorProduction, gn: factorTest, jQ: removedContentWeight};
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
		return {dy: copyDetectLshBands, dz: copyDetectLshRows, dA: copyDetectMatchThreshold, dB: copyDetectMaxTreeFiles, dC: copyDetectMinTokens, dD: copyDetectMinhashCount, dE: copyDetectShingleSize};
	});
var $elm$json$Json$Decode$int = _Json_decodeInt;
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
		return {dI: crossPrMoveCandidateBudget, dJ: crossPrMoveMatchThreshold, dK: crossPrMoveMaxDays, dL: crossPrMoveMinDistinctTokens, dM: crossPrMoveMinTokens};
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
		return {ej: moveCandidateBudget, el: moveMatchThreshold, em: moveMinDistinctTokens, en: moveMinTokens};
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
		return {eY: traceabilityTagPatterns, kB: traceabilityWeight};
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
var $author$project$Decode$decodeWeights = function (json) {
	return A2($elm$json$Json$Decode$decodeString, $author$project$Generated$Types$effortWeightsDecoder, json);
};
var $elm$core$Dict$RBEmpty_elm_builtin = {$: -2};
var $elm$core$Dict$empty = $elm$core$Dict$RBEmpty_elm_builtin;
var $author$project$Table$init = {aJ: true, aB: $elm$core$Dict$empty, Y: $elm$core$Maybe$Nothing, aZ: $elm$core$Maybe$Nothing};
var $author$project$Churn$init = $author$project$Table$init;
var $author$project$DeliveredCharts$init = {bV: _List_Nil, aK: _List_Nil, b_: _List_Nil, b5: _List_Nil, b8: _List_Nil, cg: _List_Nil, ci: _List_Nil};
var $author$project$MonthlyTrends$init = {aw: _List_Nil};
var $author$project$DeliveredSummaryTable$init = {bs: $author$project$DeliveredCharts$init, bH: $author$project$Table$init, bM: $author$project$MonthlyTrends$init};
var $author$project$LocVelocity$init = {bV: $elm$core$Dict$empty, bB: $elm$core$Dict$empty};
var $author$project$LocVelocityTable$init = {bq: $author$project$LocVelocity$init, bH: $author$project$Table$init};
var $author$project$ModuleSummaryTable$init = $author$project$Table$init;
var $author$project$OpenPrsTable$init = $author$project$Table$init;
var $author$project$ReportTable$init = $author$project$Table$init;
var $author$project$ThemeToggle$Dark = 1;
var $author$project$ThemeToggle$Light = 0;
var $author$project$ThemeToggle$init = function (initialTheme) {
	return (initialTheme === 'dark') ? 1 : 0;
};
var $author$project$WeightedBreakdown$init = {aI: _List_Nil, aR: _List_Nil, aS: _List_Nil, aT: _List_Nil, aV: _List_Nil, aY: _List_Nil};
var $author$project$WeightsPanel$init = {a9: $elm$core$Maybe$Nothing, aP: $elm$core$Maybe$Nothing, aQ: $elm$core$Maybe$Nothing, ba: $elm$core$Maybe$Nothing, bb: $elm$core$Maybe$Nothing, bc: $elm$core$Maybe$Nothing};
var $author$project$WeightedBreakdownTable$init = {bq: $author$project$WeightedBreakdown$init, bY: $author$project$Table$init, cE: $author$project$Table$init, I: $author$project$WeightsPanel$init};
var $author$project$Model$DecodeError = function (a) {
	return {$: 1, a: a};
};
var $author$project$Model$Loaded = function (a) {
	return {$: 0, a: a};
};
var $author$project$Generated$Types$Row = F9(
	function (identity, counts, summary, file, moduleInfo, monthlyTrend, locVelocity, churn, weightedLoc) {
		return {dv: churn, cm: counts, gp: file, a7: identity, ho: locVelocity, eh: moduleInfo, ix: monthlyTrend, eS: summary, e2: weightedLoc};
	});
var $author$project$Generated$Types$ChurnInfo = F2(
	function (prePrLines, churnPct) {
		return {fB: churnPct, jF: prePrLines};
	});
var $elm$json$Json$Decode$null = _Json_decodeNull;
var $elm$json$Json$Decode$oneOf = _Json_oneOf;
var $elm$json$Json$Decode$nullable = function (decoder) {
	return $elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				$elm$json$Json$Decode$null($elm$core$Maybe$Nothing),
				A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, decoder)
			]));
};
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
		return {jw: path, eO: status};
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
		return {fp: bucket, ed: linesAdded, ee: linesRemoved, jK: prsMerged, jL: prsOpened};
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
		return {bY: closed, f9: delivered, dV: fileCount, eh: moduleInfo, jg: noActivity, bD: prs};
	});
var $author$project$Generated$Types$ModuleEffortTotals = F3(
	function (prs, fileCount, lines) {
		return {dV: fileCount, cD: lines, bD: prs};
	});
var $author$project$Generated$Types$LineTotal = F4(
	function (added, removed, net, totalChange) {
		return {e9: added, iW: net, jP: removed, kw: totalChange};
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
		return {ip: mergedPrs, iw: month, jr: openedPrs};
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
										return {dG: createdOn, io: mergedOn, jB: prId, jC: prState, jE: prUrl, bD: prs, jT: repo, j$: rowType, ay: title, kG: user};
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
var $author$project$Generated$Types$Module = 5;
var $author$project$Generated$Types$MonthlyTrend = 11;
var $author$project$Generated$Types$OpenFile = 7;
var $author$project$Generated$Types$OpenGrandTotal = 10;
var $author$project$Generated$Types$OpenPr = 6;
var $author$project$Generated$Types$OpenSubtotal = 8;
var $author$project$Generated$Types$OpenTotal = 9;
var $author$project$Generated$Types$Pr = 0;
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
		return {fn: breakdown, hn: lineStats, dh: total};
	});
var $author$project$Generated$Types$BreakdownCounts = F4(
	function (_new, modified, test, production) {
		return {iu: modified, iX: _new, jI: production, kf: test};
	});
var $author$project$Generated$Types$LineDelta = F2(
	function (added, removed) {
		return {e9: added, jP: removed};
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
		return {fi: blankAdded, fj: blankRemoved, fD: commentAdded, fF: commentRemoved, j4: sourceAdded, j5: sourceRemoved};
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
		return {bY: closed, f9: delivered};
	});
var $author$project$Generated$Types$EffortTotals = F2(
	function (prs, lines) {
		return {cD: lines, bD: prs};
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
		return {fn: breakdown, jy: pointsAdded, jz: pointsRemoved, eO: status};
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
																																																																																																																																																																													return {fa: addedPoints, fE: commentPoints, fL: copiedLines, fM: copyBranchComment, fN: copyBranchDoc, fO: copyBranchProduction, fP: copyBranchTest, fQ: copyComment, fR: copyDoc, fS: copyNestedComment, fT: copyNestedDoc, fU: copyNestedProduction, fV: copyNestedTest, fW: copyNeutralCode, fX: copyNeutralComment, fY: copyNeutralDoc, fZ: copyPlainComment, f_: copyPlainDoc, f$: copyPlainProduction, f0: copyPlainTest, f1: copyPoints, f2: copyProduction, f3: copyTest, gc: docPoints, gr: formattingBranchComment, gs: formattingBranchDoc, gt: formattingBranchProduction, gu: formattingBranchTest, gv: formattingComment, gw: formattingDoc, gx: formattingNestedComment, gy: formattingNestedDoc, gz: formattingNestedProduction, gA: formattingNestedTest, gB: formattingNeutralCode, gC: formattingNeutralComment, gD: formattingNeutralDoc, gE: formattingPlainComment, gF: formattingPlainDoc, gG: formattingPlainProduction, gH: formattingPlainTest, gI: formattingPoints, gJ: formattingProduction, gK: formattingTest, gO: highBranchComment, gP: highBranchDoc, gQ: highBranchProduction, gR: highBranchTest, gS: highComment, gT: highDoc, gU: highNestedComment, gV: highNestedDoc, gW: highNestedProduction, gX: highNestedTest, gY: highNeutralCode, gZ: highNeutralComment, g_: highNeutralDoc, g$: highPlainComment, g0: highPlainDoc, g1: highPlainProduction, g2: highPlainTest, g3: highPoints, g4: highProduction, g5: highTest, hq: lowBranchComment, hr: lowBranchDoc, hs: lowBranchProduction, ht: lowBranchTest, hu: lowComment, hv: lowDoc, hw: lowNestedComment, hx: lowNestedDoc, hy: lowNestedProduction, hz: lowNestedTest, hA: lowNeutralCode, hB: lowNeutralComment, hC: lowNeutralDoc, hD: lowPlainComment, hE: lowPlainDoc, hF: lowPlainProduction, hG: lowPlainTest, hH: lowPoints, hI: lowProduction, hJ: lowTest, hM: mediumHighBranchComment, hN: mediumHighBranchDoc, hO: mediumHighBranchProduction, hP: mediumHighBranchTest, hQ: mediumHighComment, hR: mediumHighDoc, hS: mediumHighNestedComment, hT: mediumHighNestedDoc, hU: mediumHighNestedProduction, hV: mediumHighNestedTest, hW: mediumHighNeutralCode, hX: mediumHighNeutralComment, hY: mediumHighNeutralDoc, hZ: mediumHighPlainComment, h_: mediumHighPlainDoc, h$: mediumHighPlainProduction, h0: mediumHighPlainTest, h1: mediumHighPoints, h2: mediumHighProduction, h3: mediumHighTest, h4: mediumLowBranchComment, h5: mediumLowBranchDoc, h6: mediumLowBranchProduction, h7: mediumLowBranchTest, h8: mediumLowComment, h9: mediumLowDoc, ia: mediumLowNestedComment, ib: mediumLowNestedDoc, ic: mediumLowNestedProduction, id: mediumLowNestedTest, ie: mediumLowNeutralCode, $8: mediumLowNeutralComment, ig: mediumLowNeutralDoc, ih: mediumLowPlainComment, ii: mediumLowPlainDoc, ij: mediumLowPlainProduction, ik: mediumLowPlainTest, il: mediumLowPoints, im: mediumLowProduction, $9: mediumLowTest, iy: moveBranchComment, iz: moveBranchDoc, iA: moveBranchProduction, iB: moveBranchTest, iC: moveComment, iD: moveDoc, iE: moveNestedComment, iF: moveNestedDoc, iG: moveNestedProduction, iH: moveNestedTest, iI: moveNeutralCode, iJ: moveNeutralComment, iK: moveNeutralDoc, iL: movePlainComment, iM: movePlainDoc, iN: movePlainProduction, iO: movePlainTest, iP: movePoints, iQ: moveProduction, iR: moveTest, iS: movedLines, iT: movedLinesCrossPr, iY: newBranchComment, iZ: newBranchDoc, i_: newBranchProduction, i$: newBranchTest, i0: newComment, i1: newDoc, i2: newNestedComment, i3: newNestedDoc, i4: newNestedProduction, i5: newNestedTest, i6: newNeutralCode, i7: newNeutralComment, i8: newNeutralDoc, i9: newPlainComment, ja: newPlainDoc, jb: newPlainProduction, jc: newPlainTest, jd: newPoints, je: newProduction, jf: newTest, jD: prTouchedLines, jJ: productionPoints, jR: removedPoints, kg: testPoints, ky: traceabilityAddedRemovedCount, kz: traceabilityPoints, kA: traceabilityRelocatedCount};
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
var $author$project$Decode$decodeRows = function (json) {
	return A2(
		$elm$json$Json$Decode$decodeString,
		$elm$json$Json$Decode$list($author$project$Generated$Types$rowDecoder),
		json);
};
var $author$project$Decode$modelFromRowsJson = function (json) {
	var _v0 = $author$project$Decode$decodeRows(json);
	if (!_v0.$) {
		var rows = _v0.a;
		return $author$project$Model$Loaded(rows);
	} else {
		var error = _v0.a;
		return $author$project$Model$DecodeError(
			$elm$json$Json$Decode$errorToString(error));
	}
};
var $elm$core$Platform$Cmd$batch = _Platform_batch;
var $elm$core$Platform$Cmd$none = $elm$core$Platform$Cmd$batch(_List_Nil);
var $author$project$Main$init = function (flags) {
	return _Utils_Tuple2(
		{
			aA: flags.aA,
			dv: $author$project$Churn$init,
			bt: $author$project$DeliveredSummaryTable$init,
			a8: $author$project$Decode$decodeLegends(flags.a8),
			bx: $author$project$LocVelocityTable$init,
			by: $author$project$ModuleSummaryTable$init,
			bd: $author$project$Decode$decodeNotices(flags.bd),
			bA: $author$project$OpenPrsTable$init,
			ca: $author$project$Decode$modelFromRowsJson(flags.cW),
			bF: $author$project$ReportTable$init,
			bJ: $author$project$ThemeToggle$init(flags.dg),
			bR: $author$project$WeightedBreakdownTable$init,
			bl: $author$project$Decode$decodeWeights(flags.bl)
		},
		$elm$core$Platform$Cmd$none);
};
var $elm$core$Platform$Sub$batch = _Platform_batch;
var $elm$core$Platform$Sub$none = $elm$core$Platform$Sub$batch(_List_Nil);
var $author$project$Main$ChurnMsg = function (a) {
	return {$: 0, a: a};
};
var $author$project$Main$DeliveredSummaryTableMsg = function (a) {
	return {$: 4, a: a};
};
var $author$project$Main$LocVelocityTableMsg = function (a) {
	return {$: 6, a: a};
};
var $author$project$Main$ModuleSummaryTableMsg = function (a) {
	return {$: 5, a: a};
};
var $author$project$Main$OpenPrsTableMsg = function (a) {
	return {$: 3, a: a};
};
var $author$project$Main$ReportTableMsg = function (a) {
	return {$: 2, a: a};
};
var $author$project$Main$WeightedBreakdownTableMsg = function (a) {
	return {$: 1, a: a};
};
var $elm$core$Platform$Cmd$map = _Platform_map;
var $elm$json$Json$Encode$string = _Json_wrap;
var $author$project$Main$setTheme = _Platform_outgoingPort('setTheme', $elm$json$Json$Encode$string);
var $author$project$ThemeToggle$themeString = function (state) {
	if (!state) {
		return 'light';
	} else {
		return 'dark';
	}
};
var $author$project$ThemeToggle$toggle = F2(
	function (_v0, state) {
		if (!state) {
			return 1;
		} else {
			return 0;
		}
	});
var $author$project$Churn$TableMsg = $elm$core$Basics$identity;
var $author$project$Table$GotFilterButtonRect = F3(
	function (a, b, c) {
		return {$: 2, a: a, b: b, c: c};
	});
var $elm$core$Basics$composeL = F3(
	function (g, f, x) {
		return g(
			f(x));
	});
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
var $elm$core$Set$Set_elm_builtin = $elm$core$Basics$identity;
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
var $elm$core$Set$remove = F2(
	function (key, _v0) {
		var dict = _v0;
		return A2($elm$core$Dict$remove, key, dict);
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
var $elm$core$String$toLower = _String_toLower;
var $author$project$Table$visibleValues = function (f) {
	return A2(
		$elm$core$List$filter,
		function (v) {
			return A2(
				$elm$core$String$contains,
				$elm$core$String$toLower(f.bG),
				$elm$core$String$toLower(v));
		},
		f.bW);
};
var $author$project$Table$clearAllVisible = function (f) {
	return _Utils_update(
		f,
		{
			P: A3(
				$elm$core$List$foldl,
				$elm$core$Set$remove,
				f.P,
				$author$project$Table$visibleValues(f))
		});
};
var $elm$core$Set$empty = $elm$core$Dict$empty;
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
var $elm$browser$Browser$Dom$getElement = _Browser_getElement;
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
var $author$project$Table$mapOpenFilter = F2(
	function (f, state) {
		return _Utils_update(
			state,
			{
				Y: A2($elm$core$Maybe$map, f, state.Y)
			});
	});
var $elm$core$Basics$min = F2(
	function (x, y) {
		return (_Utils_cmp(x, y) < 0) ? x : y;
	});
var $elm$core$Basics$not = _Basics_not;
var $author$project$Table$selectAllVisible = function (f) {
	return _Utils_update(
		f,
		{
			P: A3(
				$elm$core$List$foldl,
				$elm$core$Set$insert,
				f.P,
				$author$project$Table$visibleValues(f))
		});
};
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
var $elm$core$Set$size = function (_v0) {
	var dict = _v0;
	return $elm$core$Dict$size(dict);
};
var $elm$core$Dict$member = F2(
	function (key, dict) {
		var _v0 = A2($elm$core$Dict$get, key, dict);
		if (!_v0.$) {
			return true;
		} else {
			return false;
		}
	});
var $elm$core$Set$member = F2(
	function (key, _v0) {
		var dict = _v0;
		return A2($elm$core$Dict$member, key, dict);
	});
var $author$project$Table$toggleValue = F2(
	function (v, f) {
		return _Utils_update(
			f,
			{
				P: A2($elm$core$Set$member, v, f.P) ? A2($elm$core$Set$remove, v, f.P) : A2($elm$core$Set$insert, v, f.P)
			});
	});
var $elm$core$Maybe$withDefault = F2(
	function (_default, maybe) {
		if (!maybe.$) {
			var value = maybe.a;
			return value;
		} else {
			return _default;
		}
	});
var $author$project$Table$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				var col = msg.a;
				var ascending = _Utils_eq(
					state.aZ,
					$elm$core$Maybe$Just(col)) ? (!state.aJ) : true;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{
							aJ: ascending,
							aZ: $elm$core$Maybe$Just(col)
						}),
					$elm$core$Platform$Cmd$none);
			case 1:
				var col = msg.a;
				var domId = msg.b;
				var values = msg.c;
				var _v1 = state.Y;
				if (!_v1.$) {
					var f = _v1.a;
					return _Utils_eq(f.a3, col) ? _Utils_Tuple2(
						_Utils_update(
							state,
							{Y: $elm$core$Maybe$Nothing}),
						$elm$core$Platform$Cmd$none) : _Utils_Tuple2(
						state,
						A2(
							$elm$core$Task$attempt,
							A2($author$project$Table$GotFilterButtonRect, col, values),
							$elm$browser$Browser$Dom$getElement(domId)));
				} else {
					return _Utils_Tuple2(
						state,
						A2(
							$elm$core$Task$attempt,
							A2($author$project$Table$GotFilterButtonRect, col, values),
							$elm$browser$Browser$Dom$getElement(domId)));
				}
			case 2:
				if (!msg.c.$) {
					var col = msg.a;
					var values = msg.b;
					var el = msg.c.a;
					var top = ((el.b0.ck - el.bQ.ck) + el.b0.d1) + 4;
					var left = el.b0.e4 - el.bQ.e4;
					var current = A2(
						$elm$core$Maybe$withDefault,
						$elm$core$Set$fromList(values),
						A2($elm$core$Dict$get, col, state.aB));
					var clampedTop = (_Utils_cmp(top + 320, el.bQ.d1) > 0) ? A2($elm$core$Basics$max, 8, ((el.b0.ck - el.bQ.ck) - 320) - 4) : top;
					var clampedLeft = A2(
						$elm$core$Basics$max,
						8,
						A2($elm$core$Basics$min, left, el.bQ.kM - 288));
					return _Utils_Tuple2(
						_Utils_update(
							state,
							{
								Y: $elm$core$Maybe$Just(
									{
										bW: values,
										a3: col,
										cU: $elm$core$Maybe$Just(
											{ec: clampedLeft, eX: clampedTop}),
										bG: '',
										P: current
									})
							}),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(state, $elm$core$Platform$Cmd$none);
				}
			case 3:
				var s = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Table$mapOpenFilter,
						function (f) {
							return _Utils_update(
								f,
								{bG: s});
						},
						state),
					$elm$core$Platform$Cmd$none);
			case 4:
				var v = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Table$mapOpenFilter,
						$author$project$Table$toggleValue(v),
						state),
					$elm$core$Platform$Cmd$none);
			case 5:
				return _Utils_Tuple2(
					A2($author$project$Table$mapOpenFilter, $author$project$Table$selectAllVisible, state),
					$elm$core$Platform$Cmd$none);
			case 6:
				return _Utils_Tuple2(
					A2($author$project$Table$mapOpenFilter, $author$project$Table$clearAllVisible, state),
					$elm$core$Platform$Cmd$none);
			case 7:
				var _v2 = state.Y;
				if (!_v2.$) {
					var f = _v2.a;
					var filters = _Utils_eq(
						$elm$core$Set$size(f.P),
						$elm$core$List$length(f.bW)) ? A2($elm$core$Dict$remove, f.a3, state.aB) : A3($elm$core$Dict$insert, f.a3, f.P, state.aB);
					return _Utils_Tuple2(
						_Utils_update(
							state,
							{aB: filters, Y: $elm$core$Maybe$Nothing}),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(state, $elm$core$Platform$Cmd$none);
				}
			default:
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{Y: $elm$core$Maybe$Nothing}),
					$elm$core$Platform$Cmd$none);
		}
	});
var $author$project$Churn$update = F2(
	function (msg, state) {
		var tableMsg = msg;
		var _v1 = A2($author$project$Table$update, tableMsg, state);
		var next = _v1.a;
		var cmd = _v1.b;
		return _Utils_Tuple2(
			next,
			A2($elm$core$Platform$Cmd$map, $elm$core$Basics$identity, cmd));
	});
var $author$project$DeliveredSummaryTable$TableMsg = function (a) {
	return {$: 0, a: a};
};
var $author$project$DeliveredCharts$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				var h = msg.a;
				return _Utils_update(
					state,
					{bV: h});
			case 1:
				var h = msg.a;
				return _Utils_update(
					state,
					{b5: h});
			case 2:
				var h = msg.a;
				return _Utils_update(
					state,
					{b_: h});
			case 3:
				var h = msg.a;
				return _Utils_update(
					state,
					{b8: h});
			case 4:
				var h = msg.a;
				return _Utils_update(
					state,
					{aK: h});
			case 5:
				var h = msg.a;
				return _Utils_update(
					state,
					{cg: h});
			default:
				var h = msg.a;
				return _Utils_update(
					state,
					{ci: h});
		}
	});
var $author$project$MonthlyTrends$update = F2(
	function (msg, state) {
		var hovering = msg;
		return _Utils_update(
			state,
			{aw: hovering});
	});
var $author$project$DeliveredSummaryTable$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				var tableMsg = msg.a;
				var _v1 = A2($author$project$Table$update, tableMsg, state.bH);
				var next = _v1.a;
				var cmd = _v1.b;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{bH: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$DeliveredSummaryTable$TableMsg, cmd));
			case 1:
				var trendMsg = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{
							bM: A2($author$project$MonthlyTrends$update, trendMsg, state.bM)
						}),
					$elm$core$Platform$Cmd$none);
			default:
				var chartsMsg = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{
							bs: A2($author$project$DeliveredCharts$update, chartsMsg, state.bs)
						}),
					$elm$core$Platform$Cmd$none);
		}
	});
var $author$project$LocVelocityTable$TableMsg = function (a) {
	return {$: 0, a: a};
};
var $author$project$LocVelocity$update = F2(
	function (msg, state) {
		if (!msg.$) {
			var user = msg.a;
			var hover = msg.b;
			return _Utils_update(
				state,
				{
					bB: A3($elm$core$Dict$insert, user, hover, state.bB)
				});
		} else {
			var user = msg.a;
			var hover = msg.b;
			return _Utils_update(
				state,
				{
					bV: A3($elm$core$Dict$insert, user, hover, state.bV)
				});
		}
	});
var $author$project$LocVelocityTable$update = F2(
	function (msg, state) {
		if (!msg.$) {
			var tableMsg = msg.a;
			var _v1 = A2($author$project$Table$update, tableMsg, state.bH);
			var next = _v1.a;
			var cmd = _v1.b;
			return _Utils_Tuple2(
				_Utils_update(
					state,
					{bH: next}),
				A2($elm$core$Platform$Cmd$map, $author$project$LocVelocityTable$TableMsg, cmd));
		} else {
			var chartMsg = msg.a;
			return _Utils_Tuple2(
				_Utils_update(
					state,
					{
						bq: A2($author$project$LocVelocity$update, chartMsg, state.bq)
					}),
				$elm$core$Platform$Cmd$none);
		}
	});
var $author$project$ModuleSummaryTable$TableMsg = $elm$core$Basics$identity;
var $author$project$ModuleSummaryTable$update = F2(
	function (msg, state) {
		var tableMsg = msg;
		var _v1 = A2($author$project$Table$update, tableMsg, state);
		var next = _v1.a;
		var cmd = _v1.b;
		return _Utils_Tuple2(
			next,
			A2($elm$core$Platform$Cmd$map, $elm$core$Basics$identity, cmd));
	});
var $author$project$OpenPrsTable$TableMsg = $elm$core$Basics$identity;
var $author$project$OpenPrsTable$update = F2(
	function (msg, state) {
		var tableMsg = msg;
		var _v1 = A2($author$project$Table$update, tableMsg, state);
		var next = _v1.a;
		var cmd = _v1.b;
		return _Utils_Tuple2(
			next,
			A2($elm$core$Platform$Cmd$map, $elm$core$Basics$identity, cmd));
	});
var $author$project$ReportTable$TableMsg = $elm$core$Basics$identity;
var $author$project$ReportTable$update = F2(
	function (msg, state) {
		var tableMsg = msg;
		var _v1 = A2($author$project$Table$update, tableMsg, state);
		var next = _v1.a;
		var cmd = _v1.b;
		return _Utils_Tuple2(
			next,
			A2($elm$core$Platform$Cmd$map, $elm$core$Basics$identity, cmd));
	});
var $author$project$WeightedBreakdownTable$ClosedMsg = function (a) {
	return {$: 1, a: a};
};
var $author$project$WeightedBreakdownTable$MergedMsg = function (a) {
	return {$: 0, a: a};
};
var $author$project$WeightedBreakdown$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				var h = msg.a;
				return _Utils_update(
					state,
					{aT: h});
			case 1:
				var h = msg.a;
				return _Utils_update(
					state,
					{aS: h});
			case 2:
				var h = msg.a;
				return _Utils_update(
					state,
					{aY: h});
			case 3:
				var h = msg.a;
				return _Utils_update(
					state,
					{aR: h});
			case 4:
				var h = msg.a;
				return _Utils_update(
					state,
					{aI: h});
			default:
				var h = msg.a;
				return _Utils_update(
					state,
					{aV: h});
		}
	});
var $author$project$WeightsPanel$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				var b = msg.a;
				return _Utils_update(
					state,
					{
						a9: $elm$core$Maybe$Just(b)
					});
			case 1:
				var w = msg.a;
				return _Utils_update(
					state,
					{
						bc: $elm$core$Maybe$Just(w)
					});
			case 2:
				var c = msg.a;
				return _Utils_update(
					state,
					{
						aP: $elm$core$Maybe$Just(c)
					});
			case 3:
				var f = msg.a;
				return _Utils_update(
					state,
					{
						aQ: $elm$core$Maybe$Just(f)
					});
			case 4:
				var t = msg.a;
				return _Utils_update(
					state,
					{
						bb: $elm$core$Maybe$Just(t)
					});
			case 5:
				var t = msg.a;
				return _Utils_update(
					state,
					{
						ba: $elm$core$Maybe$Just(t)
					});
			default:
				return _Utils_update(
					state,
					{a9: $elm$core$Maybe$Nothing, aP: $elm$core$Maybe$Nothing, aQ: $elm$core$Maybe$Nothing, ba: $elm$core$Maybe$Nothing, bb: $elm$core$Maybe$Nothing, bc: $elm$core$Maybe$Nothing});
		}
	});
var $author$project$WeightedBreakdownTable$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				var tableMsg = msg.a;
				var _v1 = A2($author$project$Table$update, tableMsg, state.cE);
				var next = _v1.a;
				var cmd = _v1.b;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{cE: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$WeightedBreakdownTable$MergedMsg, cmd));
			case 1:
				var tableMsg = msg.a;
				var _v2 = A2($author$project$Table$update, tableMsg, state.bY);
				var next = _v2.a;
				var cmd = _v2.b;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{bY: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$WeightedBreakdownTable$ClosedMsg, cmd));
			case 2:
				var chartMsg = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{
							bq: A2($author$project$WeightedBreakdown$update, chartMsg, state.bq)
						}),
					$elm$core$Platform$Cmd$none);
			default:
				var panelMsg = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{
							I: A2($author$project$WeightsPanel$update, panelMsg, state.I)
						}),
					$elm$core$Platform$Cmd$none);
		}
	});
var $author$project$Main$update = F2(
	function (msg, model) {
		switch (msg.$) {
			case 0:
				var churnMsg = msg.a;
				var _v1 = A2($author$project$Churn$update, churnMsg, model.dv);
				var nextChurn = _v1.a;
				var cmd = _v1.b;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{dv: nextChurn}),
					A2($elm$core$Platform$Cmd$map, $author$project$Main$ChurnMsg, cmd));
			case 1:
				var tableMsg = msg.a;
				var _v2 = A2($author$project$WeightedBreakdownTable$update, tableMsg, model.bR);
				var next = _v2.a;
				var cmd = _v2.b;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bR: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$Main$WeightedBreakdownTableMsg, cmd));
			case 2:
				var tableMsg = msg.a;
				var _v3 = A2($author$project$ReportTable$update, tableMsg, model.bF);
				var next = _v3.a;
				var cmd = _v3.b;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bF: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$Main$ReportTableMsg, cmd));
			case 3:
				var tableMsg = msg.a;
				var _v4 = A2($author$project$OpenPrsTable$update, tableMsg, model.bA);
				var next = _v4.a;
				var cmd = _v4.b;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bA: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$Main$OpenPrsTableMsg, cmd));
			case 4:
				var tableMsg = msg.a;
				var _v5 = A2($author$project$DeliveredSummaryTable$update, tableMsg, model.bt);
				var next = _v5.a;
				var cmd = _v5.b;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bt: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$Main$DeliveredSummaryTableMsg, cmd));
			case 5:
				var tableMsg = msg.a;
				var _v6 = A2($author$project$ModuleSummaryTable$update, tableMsg, model.by);
				var next = _v6.a;
				var cmd = _v6.b;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{by: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$Main$ModuleSummaryTableMsg, cmd));
			case 6:
				var tableMsg = msg.a;
				var _v7 = A2($author$project$LocVelocityTable$update, tableMsg, model.bx);
				var next = _v7.a;
				var cmd = _v7.b;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bx: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$Main$LocVelocityTableMsg, cmd));
			default:
				var toggleMsg = msg.a;
				var next = A2($author$project$ThemeToggle$toggle, toggleMsg, model.bJ);
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bJ: next}),
					$author$project$Main$setTheme(
						$author$project$ThemeToggle$themeString(next)));
		}
	});
var $elm$html$Html$div = _VirtualDom_node('div');
var $elm$virtual_dom$VirtualDom$text = _VirtualDom_text;
var $elm$html$Html$text = $elm$virtual_dom$VirtualDom$text;
var $author$project$Model$view = function (model) {
	if (!model.$) {
		var rows = model.a;
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					$elm$html$Html$text(
					$elm$core$String$fromInt(
						$elm$core$List$length(rows)) + ' row(s) loaded.')
				]));
	} else {
		var message = model.a;
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					$elm$html$Html$text('Failed to load report data: ' + message)
				]));
	}
};
var $author$project$Main$ThemeToggleMsg = function (a) {
	return {$: 7, a: a};
};
var $elm$virtual_dom$VirtualDom$map = _VirtualDom_map;
var $elm$html$Html$map = $elm$virtual_dom$VirtualDom$map;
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
var $elm$html$Html$a = _VirtualDom_node('a');
var $author$project$Churn$churnRows = function (rows) {
	return A2(
		$elm$core$List$filter,
		function (r) {
			return r.a7.j$ === 13;
		},
		rows);
};
var $elm$core$Basics$always = F2(
	function (a, _v0) {
		return a;
	});
var $elm$core$Maybe$andThen = F2(
	function (callback, maybeValue) {
		if (!maybeValue.$) {
			var value = maybeValue.a;
			return callback(value);
		} else {
			return $elm$core$Maybe$Nothing;
		}
	});
var $elm$core$String$cons = _String_cons;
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
var $elm$core$String$padLeft = F3(
	function (n, _char, string) {
		return _Utils_ap(
			A2(
				$elm$core$String$repeat,
				n - $elm$core$String$length(string),
				$elm$core$String$fromChar(_char)),
			string);
	});
var $elm$core$Basics$pow = _Basics_pow;
var $elm$core$Basics$round = _Basics_round;
var $author$project$Churn$formatFixed = F2(
	function (decimals, v) {
		var factor = A2($elm$core$Basics$pow, 10, decimals);
		var scaled = $elm$core$Basics$round(v * factor);
		var whole = $elm$core$Basics$floor(scaled / factor);
		var fracDigits = A3(
			$elm$core$String$padLeft,
			decimals,
			'0',
			$elm$core$String$fromInt(
				$elm$core$Basics$round(scaled - (whole * factor))));
		return $elm$core$String$fromInt(whole) + ('.' + fracDigits);
	});
var $author$project$Churn$churnPctText = function (row) {
	var _v0 = A2(
		$elm$core$Maybe$andThen,
		function ($) {
			return $.fB;
		},
		row.dv);
	if (!_v0.$) {
		var pct = _v0.a;
		return A2($author$project$Churn$formatFixed, 2, pct) + '%';
	} else {
		return 'N/A';
	}
};
var $author$project$Churn$filePathText = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		'',
		A2(
			$elm$core$Maybe$map,
			function ($) {
				return $.jw;
			},
			row.gp));
};
var $elm$html$Html$Attributes$stringProperty = F2(
	function (key, string) {
		return A2(
			_VirtualDom_property,
			key,
			$elm$json$Json$Encode$string(string));
	});
var $elm$html$Html$Attributes$class = $elm$html$Html$Attributes$stringProperty('className');
var $elm$html$Html$Attributes$href = function (url) {
	return A2(
		$elm$html$Html$Attributes$stringProperty,
		'href',
		_VirtualDom_noJavaScriptUri(url));
};
var $author$project$Table$linkColumn = function (opts) {
	return {
		al: opts.al,
		be: false,
		aX: $elm$core$Maybe$Just(
			function (row) {
				var _v0 = opts.g9(row);
				if (!_v0.$) {
					var url = _v0.a;
					return A2(
						$elm$html$Html$a,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('pr-link'),
								$elm$html$Html$Attributes$href(url)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								opts.as(row))
							]));
				} else {
					return $elm$html$Html$text(
						opts.as(row));
				}
			}),
		ar: opts.ar,
		as: opts.as
	};
};
var $author$project$Table$numericColumn = function (opts) {
	return {al: opts.al, be: true, aX: $elm$core$Maybe$Nothing, ar: opts.ar, as: opts.as};
};
var $author$project$Churn$prePrLinesText = function (row) {
	var _v0 = A2(
		$elm$core$Maybe$andThen,
		function ($) {
			return $.jF;
		},
		row.dv);
	if (!_v0.$) {
		var lines = _v0.a;
		return $elm$core$String$fromInt(lines);
	} else {
		return 'N/A';
	}
};
var $author$project$Table$textColumn = function (opts) {
	return {al: opts.al, be: false, aX: $elm$core$Maybe$Nothing, ar: opts.ar, as: opts.as};
};
var $author$project$Churn$config = {
	fC: _List_fromArray(
		[
			$author$project$Table$linkColumn(
			{
				g9: function (row) {
					return row.a7.jE;
				},
				al: 'File',
				ar: true,
				as: $author$project$Churn$filePathText
			}),
			$author$project$Table$numericColumn(
			{al: 'Churn %', ar: false, as: $author$project$Churn$churnPctText}),
			$author$project$Table$numericColumn(
			{al: 'Pre-PR Lines', ar: false, as: $author$project$Churn$prePrLinesText}),
			$author$project$Table$numericColumn(
			{
				al: 'Lines Added',
				ar: false,
				as: function (r) {
					return $elm$core$String$fromInt(r.cm.dh.e9);
				}
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Lines Removed',
				ar: false,
				as: function (r) {
					return $elm$core$String$fromInt(r.cm.dh.jP);
				}
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Total Change',
				ar: false,
				as: function (r) {
					return $elm$core$String$fromInt(r.cm.dh.kw);
				}
			}),
			$author$project$Table$numericColumn(
			{
				al: 'PR #',
				ar: false,
				as: function (r) {
					return $elm$core$String$fromInt(
						A2($elm$core$Maybe$withDefault, 0, r.a7.jB));
				}
			}),
			$author$project$Table$textColumn(
			{
				al: 'PR State',
				ar: false,
				as: function (r) {
					return A2($elm$core$Maybe$withDefault, '', r.a7.jC);
				}
			}),
			$author$project$Table$textColumn(
			{
				al: 'User',
				ar: false,
				as: function (r) {
					return r.a7.kG;
				}
			}),
			$author$project$Table$textColumn(
			{
				al: 'Repo',
				ar: false,
				as: function (r) {
					return r.a7.jT;
				}
			})
		]),
	gL: $elm$core$Maybe$Nothing,
	ha: 'churn-table',
	j_: $elm$core$Basics$always($elm$core$Maybe$Nothing)
};
var $elm$html$Html$details = _VirtualDom_node('details');
var $elm$html$Html$h2 = _VirtualDom_node('h2');
var $elm$html$Html$Attributes$id = $elm$html$Html$Attributes$stringProperty('id');
var $elm$virtual_dom$VirtualDom$style = _VirtualDom_style;
var $elm$html$Html$Attributes$style = $elm$virtual_dom$VirtualDom$style;
var $elm$html$Html$summary = _VirtualDom_node('summary');
var $elm$html$Html$h3 = _VirtualDom_node('h3');
var $elm$core$List$isEmpty = function (xs) {
	if (!xs.b) {
		return true;
	} else {
		return false;
	}
};
var $elm$html$Html$table = _VirtualDom_node('table');
var $elm$html$Html$tbody = _VirtualDom_node('tbody');
var $elm$html$Html$td = _VirtualDom_node('td');
var $elm$html$Html$th = _VirtualDom_node('th');
var $elm$html$Html$thead = _VirtualDom_node('thead');
var $elm$html$Html$tr = _VirtualDom_node('tr');
var $author$project$Legend$view = function (columns) {
	return $elm$core$List$isEmpty(columns) ? $elm$html$Html$text('') : A2(
		$elm$html$Html$div,
		_List_Nil,
		_List_fromArray(
			[
				A2(
				$elm$html$Html$h3,
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text('Legend')
					])),
				A2(
				$elm$html$Html$table,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('legend')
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
								_List_fromArray(
									[
										A2(
										$elm$html$Html$th,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text('Column')
											])),
										A2(
										$elm$html$Html$th,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text('Meaning')
											]))
									]))
							])),
						A2(
						$elm$html$Html$tbody,
						_List_Nil,
						A2(
							$elm$core$List$map,
							function (_v0) {
								var label = _v0.a;
								var desc = _v0.b;
								return A2(
									$elm$html$Html$tr,
									_List_Nil,
									_List_fromArray(
										[
											A2(
											$elm$html$Html$td,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(label)
												])),
											A2(
											$elm$html$Html$td,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(desc)
												]))
										]));
							},
							columns))
					]))
			]));
};
var $elm$virtual_dom$VirtualDom$attribute = F2(
	function (key, value) {
		return A2(
			_VirtualDom_attribute,
			_VirtualDom_noOnOrFormAction(key),
			_VirtualDom_noJavaScriptOrHtmlUri(value));
	});
var $elm$html$Html$Attributes$attribute = $elm$virtual_dom$VirtualDom$attribute;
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
var $elm$core$List$all = F2(
	function (isOkay, list) {
		return !A2(
			$elm$core$List$any,
			A2($elm$core$Basics$composeL, $elm$core$Basics$not, isOkay),
			list);
	});
var $author$project$Table$passesFilters = F3(
	function (config, state, row) {
		return A2(
			$elm$core$List$all,
			function (_v0) {
				var i = _v0.a;
				var col = _v0.b;
				var _v1 = A2($elm$core$Dict$get, i, state.aB);
				if (_v1.$ === 1) {
					return true;
				} else {
					var allowed = _v1.a;
					return A2(
						$elm$core$Set$member,
						col.as(row),
						allowed);
				}
			},
			A2($elm$core$List$indexedMap, $elm$core$Tuple$pair, config.fC));
	});
var $elm$core$Basics$negate = function (n) {
	return -n;
};
var $elm$core$String$replace = F3(
	function (before, after, string) {
		return A2(
			$elm$core$String$join,
			after,
			A2($elm$core$String$split, before, string));
	});
var $elm$core$String$toFloat = _String_toFloat;
var $elm$core$String$trim = _String_trim;
var $author$project$Table$parseNumeric = function (s) {
	var cleaned = $elm$core$String$trim(
		A3(
			$elm$core$String$replace,
			'%',
			'',
			A3($elm$core$String$replace, ',', '', s)));
	return ((cleaned === '') || (cleaned === '-')) ? $elm$core$Maybe$Nothing : $elm$core$String$toFloat(cleaned);
};
var $author$project$Table$compareNumeric = F2(
	function (a, b) {
		var nb = A2(
			$elm$core$Maybe$withDefault,
			-(1 / 0),
			$author$project$Table$parseNumeric(b));
		var na = A2(
			$elm$core$Maybe$withDefault,
			-(1 / 0),
			$author$project$Table$parseNumeric(a));
		return A2($elm$core$Basics$compare, na, nb);
	});
var $author$project$Table$compareText = F2(
	function (a, b) {
		return A2(
			$elm$core$Basics$compare,
			$elm$core$String$toLower(a),
			$elm$core$String$toLower(b));
	});
var $author$project$Table$flipOrder = function (order) {
	switch (order) {
		case 0:
			return 2;
		case 2:
			return 0;
		default:
			return 1;
	}
};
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
var $elm$core$List$head = function (list) {
	if (list.b) {
		var x = list.a;
		var xs = list.b;
		return $elm$core$Maybe$Just(x);
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $author$project$Table$nth = F2(
	function (n, xs) {
		return $elm$core$List$head(
			A2($elm$core$List$drop, n, xs));
	});
var $elm$core$List$sortWith = _List_sortWith;
var $author$project$Table$sortRows = F3(
	function (config, state, rows) {
		var _v0 = A2(
			$elm$core$Maybe$andThen,
			function (c) {
				return A2($author$project$Table$nth, c, config.fC);
			},
			state.aZ);
		if (_v0.$ === 1) {
			return rows;
		} else {
			var col = _v0.a;
			var cmp = F2(
				function (ra, rb) {
					var order = col.be ? A2(
						$author$project$Table$compareNumeric,
						col.as(ra),
						col.as(rb)) : A2(
						$author$project$Table$compareText,
						col.as(ra),
						col.as(rb));
					return state.aJ ? order : $author$project$Table$flipOrder(order);
				});
			return A2($elm$core$List$sortWith, cmp, rows);
		}
	});
var $author$project$Table$filteredAndSorted = F3(
	function (config, state, rows) {
		return A3(
			$author$project$Table$sortRows,
			config,
			state,
			A2(
				$elm$core$List$filter,
				A2($author$project$Table$passesFilters, config, state),
				rows));
	});
var $elm$core$Basics$neq = _Utils_notEqual;
var $elm$html$Html$Attributes$tabindex = function (n) {
	return A2(
		_VirtualDom_attribute,
		'tabIndex',
		$elm$core$String$fromInt(n));
};
var $author$project$Table$ToggleFilterPanel = F3(
	function (a, b, c) {
		return {$: 1, a: a, b: b, c: c};
	});
var $elm$html$Html$button = _VirtualDom_node('button');
var $author$project$Table$filterButtonId = F2(
	function (tableId, col) {
		return tableId + ('-filter-btn-' + $elm$core$String$fromInt(col));
	});
var $author$project$Table$stickyAttrs = function (col) {
	return col.ar ? _List_fromArray(
		[
			$elm$html$Html$Attributes$class('sticky-col')
		]) : _List_Nil;
};
var $elm$virtual_dom$VirtualDom$Custom = function (a) {
	return {$: 3, a: a};
};
var $elm$virtual_dom$VirtualDom$on = _VirtualDom_on;
var $elm$html$Html$Events$custom = F2(
	function (event, decoder) {
		return A2(
			$elm$virtual_dom$VirtualDom$on,
			event,
			$elm$virtual_dom$VirtualDom$Custom(decoder));
	});
var $author$project$Table$stopPropagationClick = function (msg) {
	return A2(
		$elm$html$Html$Events$custom,
		'click',
		$elm$json$Json$Decode$succeed(
			{iq: msg, jH: false, kb: true}));
};
var $elm$html$Html$Attributes$type_ = $elm$html$Html$Attributes$stringProperty('type');
var $elm$core$List$member = F2(
	function (x, xs) {
		return A2(
			$elm$core$List$any,
			function (a) {
				return _Utils_eq(a, x);
			},
			xs);
	});
var $author$project$Table$uniqueOrdered = function (values) {
	return $elm$core$List$reverse(
		A3(
			$elm$core$List$foldl,
			F2(
				function (v, acc) {
					return A2($elm$core$List$member, v, acc) ? acc : A2($elm$core$List$cons, v, acc);
				}),
			_List_Nil,
			values));
};
var $author$project$Table$uniqueColumnValues = F2(
	function (col, rows) {
		return A2(
			$elm$core$List$sortWith,
			$author$project$Table$compareText,
			$author$project$Table$uniqueOrdered(
				A2($elm$core$List$map, col.as, rows)));
	});
var $author$project$Table$viewFilterRow = F3(
	function (config, state, allRows) {
		return A2(
			$elm$html$Html$tr,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('filter-row')
				]),
			A2(
				$elm$core$List$indexedMap,
				F2(
					function (i, col) {
						var values = A2($author$project$Table$uniqueColumnValues, col, allRows);
						var expanded = _Utils_eq(
							$elm$core$Maybe$Just(i),
							A2(
								$elm$core$Maybe$map,
								function ($) {
									return $.a3;
								},
								state.Y));
						var domId = A2($author$project$Table$filterButtonId, config.ha, i);
						var active = A2($elm$core$Dict$member, i, state.aB);
						var btnClass = active ? 'filter-btn filter-active' : 'filter-btn';
						return A2(
							$elm$html$Html$th,
							$author$project$Table$stickyAttrs(col),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$button,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$type_('button'),
											$elm$html$Html$Attributes$class(btnClass),
											$elm$html$Html$Attributes$id(domId),
											A2(
											$elm$html$Html$Attributes$attribute,
											'aria-expanded',
											expanded ? 'true' : 'false'),
											$author$project$Table$stopPropagationClick(
											A3($author$project$Table$ToggleFilterPanel, i, domId, values))
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('\u25BC Filter')
										]))
								]));
					}),
				config.fC));
	});
var $author$project$Table$viewGrandTotalRow = F2(
	function (config, cells) {
		return A2(
			$elm$html$Html$tr,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('grand-total')
				]),
			A3(
				$elm$core$List$map2,
				F2(
					function (col, text) {
						return A2(
							$elm$html$Html$td,
							$author$project$Table$stickyAttrs(col),
							_List_fromArray(
								[
									$elm$html$Html$text(text)
								]));
					}),
				config.fC,
				cells));
	});
var $author$project$Table$SortBy = function (a) {
	return {$: 0, a: a};
};
var $elm$virtual_dom$VirtualDom$Normal = function (a) {
	return {$: 0, a: a};
};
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
var $elm$html$Html$span = _VirtualDom_node('span');
var $author$project$Table$viewHeaderRow = F3(
	function (modern, config, state) {
		return A2(
			$elm$html$Html$tr,
			_List_Nil,
			A2(
				$elm$core$List$indexedMap,
				F2(
					function (i, col) {
						var sortAttrs = (modern && _Utils_eq(
							state.aZ,
							$elm$core$Maybe$Just(i))) ? _List_fromArray(
							[
								A2(
								$elm$html$Html$Attributes$attribute,
								'aria-sort',
								state.aJ ? 'ascending' : 'descending')
							]) : _List_Nil;
						var label = modern ? A2(
							$elm$html$Html$button,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$type_('button'),
									$elm$html$Html$Attributes$class('col-label linklike'),
									$elm$html$Html$Events$onClick(
									$author$project$Table$SortBy(i))
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(col.al)
								])) : A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('col-label'),
									$elm$html$Html$Events$onClick(
									$author$project$Table$SortBy(i))
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(col.al)
								]));
						var arrow = _Utils_eq(
							state.aZ,
							$elm$core$Maybe$Just(i)) ? (state.aJ ? ' \u25B2' : ' \u25BC') : '';
						return A2(
							$elm$html$Html$th,
							_Utils_ap(
								$author$project$Table$stickyAttrs(col),
								sortAttrs),
							_List_fromArray(
								[
									label,
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('sort-arrow'),
											A2($elm$html$Html$Attributes$attribute, 'aria-hidden', 'true')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(arrow)
										]))
								]));
					}),
				config.fC));
	});
var $author$project$Table$ApplyFilter = {$: 7};
var $author$project$Table$CancelFilter = {$: 8};
var $author$project$Table$ClearAllVisible = {$: 6};
var $author$project$Table$SelectAllVisible = {$: 5};
var $author$project$Table$SetSearch = function (a) {
	return {$: 3, a: a};
};
var $elm$core$String$fromFloat = _String_fromNumber;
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
var $elm$json$Json$Decode$at = F2(
	function (fields, decoder) {
		return A3($elm$core$List$foldr, $elm$json$Json$Decode$field, decoder, fields);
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
var $elm$html$Html$Attributes$value = $elm$html$Html$Attributes$stringProperty('value');
var $author$project$Table$ToggleValue = function (a) {
	return {$: 4, a: a};
};
var $elm$json$Json$Encode$bool = _Json_wrap;
var $elm$html$Html$Attributes$boolProperty = F2(
	function (key, bool) {
		return A2(
			_VirtualDom_property,
			key,
			$elm$json$Json$Encode$bool(bool));
	});
var $elm$html$Html$Attributes$checked = $elm$html$Html$Attributes$boolProperty('checked');
var $elm$html$Html$label = _VirtualDom_node('label');
var $author$project$Table$viewFilterValue = F2(
	function (f, v) {
		return A2(
			$elm$html$Html$label,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$input,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$type_('checkbox'),
							$elm$html$Html$Attributes$checked(
							A2($elm$core$Set$member, v, f.P)),
							$elm$html$Html$Events$onClick(
							$author$project$Table$ToggleValue(v))
						]),
					_List_Nil),
					$elm$html$Html$text(
					' ' + ((v === '') ? '(blank)' : v))
				]));
	});
var $author$project$Table$viewOpenPanel = function (state) {
	var _v0 = state.Y;
	if (_v0.$ === 1) {
		return $elm$html$Html$text('');
	} else {
		var f = _v0.a;
		var _v1 = f.cU;
		if (_v1.$ === 1) {
			return $elm$html$Html$text('');
		} else {
			var rect = _v1.a;
			return A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('filter-panel'),
						A2(
						$elm$html$Html$Attributes$style,
						'left',
						$elm$core$String$fromFloat(rect.ec) + 'px'),
						A2(
						$elm$html$Html$Attributes$style,
						'top',
						$elm$core$String$fromFloat(rect.eX) + 'px')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$input,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$type_('text'),
								$elm$html$Html$Attributes$placeholder('Search values...'),
								$elm$html$Html$Attributes$value(f.bG),
								$elm$html$Html$Events$onInput($author$project$Table$SetSearch)
							]),
						_List_Nil),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('filter-controls')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Events$onClick($author$project$Table$SelectAllVisible)
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Select all')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Events$onClick($author$project$Table$ClearAllVisible)
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Clear')
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('filter-list')
							]),
						A2(
							$elm$core$List$map,
							$author$project$Table$viewFilterValue(f),
							$author$project$Table$visibleValues(f))),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('filter-actions')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$button,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$type_('button'),
										$elm$html$Html$Events$onClick($author$project$Table$CancelFilter)
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Cancel')
									])),
								A2(
								$elm$html$Html$button,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$type_('button'),
										$elm$html$Html$Events$onClick($author$project$Table$ApplyFilter)
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Apply')
									]))
							]))
					]));
		}
	}
};
var $author$project$Table$rowClassAttrs = F2(
	function (config, row) {
		var _v0 = config.j_(row);
		if (!_v0.$) {
			var c = _v0.a;
			return _List_fromArray(
				[
					$elm$html$Html$Attributes$class(c)
				]);
		} else {
			return _List_Nil;
		}
	});
var $author$project$Table$viewRow = F2(
	function (config, row) {
		return A2(
			$elm$html$Html$tr,
			A2($author$project$Table$rowClassAttrs, config, row),
			A2(
				$elm$core$List$map,
				function (col) {
					return A2(
						$elm$html$Html$td,
						$author$project$Table$stickyAttrs(col),
						_List_fromArray(
							[
								function () {
								var _v0 = col.aX;
								if (!_v0.$) {
									var render = _v0.a;
									return render(row);
								} else {
									return $elm$html$Html$text(
										col.as(row));
								}
							}()
							]));
				},
				config.fC));
	});
var $author$project$Table$viewWith = F5(
	function (regionLabel, toMsg, config, state, allRows) {
		var visible = A3($author$project$Table$filteredAndSorted, config, state, allRows);
		var modern = !_Utils_eq(regionLabel, $elm$core$Maybe$Nothing);
		var grandTotalRow = function () {
			var _v1 = config.gL;
			if (_v1.$ === 1) {
				return _List_Nil;
			} else {
				var fn = _v1.a;
				return _List_fromArray(
					[
						A2(
						$author$project$Table$viewGrandTotalRow,
						config,
						fn(visible))
					]);
			}
		}();
		var table = A2(
			$elm$html$Html$table,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$classList(
					_List_fromArray(
						[
							_Utils_Tuple2('data-table', true),
							_Utils_Tuple2('data', modern)
						]))
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$thead,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$map,
							toMsg,
							A3($author$project$Table$viewHeaderRow, modern, config, state)),
							A2(
							$elm$html$Html$map,
							toMsg,
							A3($author$project$Table$viewFilterRow, config, state, allRows))
						])),
					A2(
					$elm$html$Html$tbody,
					_List_Nil,
					_Utils_ap(
						A2(
							$elm$core$List$map,
							$author$project$Table$viewRow(config),
							visible),
						grandTotalRow))
				]));
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					function () {
					if (!regionLabel.$) {
						var label = regionLabel.a;
						return A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('table-wrap'),
									$elm$html$Html$Attributes$tabindex(0),
									A2($elm$html$Html$Attributes$attribute, 'role', 'region'),
									A2($elm$html$Html$Attributes$attribute, 'aria-label', label)
								]),
							_List_fromArray(
								[table]));
					} else {
						return table;
					}
				}(),
					A2(
					$elm$html$Html$map,
					toMsg,
					$author$project$Table$viewOpenPanel(state))
				]));
	});
var $author$project$Table$view = $author$project$Table$viewWith($elm$core$Maybe$Nothing);
var $author$project$Churn$view = F3(
	function (state, legendColumns, rows) {
		var _v0 = $author$project$Churn$churnRows(rows);
		if (!_v0.b) {
			return $elm$html$Html$text('');
		} else {
			var nonEmpty = _v0;
			return A2(
				$elm$html$Html$details,
				_List_Nil,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$summary,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h2,
								_List_fromArray(
									[
										A2($elm$html$Html$Attributes$style, 'display', 'inline')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										'High-Churn Files (' + ($elm$core$String$fromInt(
											$elm$core$List$length(nonEmpty)) + ' files)'))
									]))
							])),
						A2(
						$elm$html$Html$a,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$id('churn')
							]),
						_List_Nil),
						A4($author$project$Table$view, $elm$core$Basics$identity, $author$project$Churn$config, state, nonEmpty),
						$author$project$Legend$view(legendColumns)
					]));
		}
	});
var $author$project$DeliveredSummaryTable$DeliveredChartsMsg = function (a) {
	return {$: 2, a: a};
};
var $author$project$DeliveredSummaryTable$TrendMsg = function (a) {
	return {$: 1, a: a};
};
var $elm$html$Html$h4 = _VirtualDom_node('h4');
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
var $author$project$MonthlyTrends$toPoint = function (info) {
	return {cE: info.ip, iw: info.iw, cO: info.jr};
};
var $author$project$MonthlyTrends$points = function (rows) {
	return A2(
		$elm$core$List$map,
		$author$project$MonthlyTrends$toPoint,
		A2(
			$elm$core$List$filter,
			function (info) {
				return info.iw !== 'TOTAL';
			},
			A2(
				$elm$core$List$filterMap,
				function ($) {
					return $.ix;
				},
				rows)));
};
var $author$project$DeliveredSummaryTable$totalRows = function (rows) {
	return A2(
		$elm$core$List$filter,
		function (r) {
			return r.a7.j$ === 3;
		},
		rows);
};
var $author$project$DeliveredCharts$Grouped = 0;
var $author$project$DeliveredCharts$OnHoverAddedRemoved = function (a) {
	return {$: 0, a: a};
};
var $author$project$DeliveredCharts$OnHoverAvgPerPr = function (a) {
	return {$: 4, a: a};
};
var $author$project$DeliveredCharts$OnHoverDeliveredShare = function (a) {
	return {$: 2, a: a};
};
var $author$project$DeliveredCharts$OnHoverMergedClosed = function (a) {
	return {$: 1, a: a};
};
var $author$project$DeliveredCharts$OnHoverNewModified = function (a) {
	return {$: 3, a: a};
};
var $author$project$DeliveredCharts$OnHoverTestProduction = function (a) {
	return {$: 5, a: a};
};
var $author$project$DeliveredCharts$OnHoverTotalShare = function (a) {
	return {$: 6, a: a};
};
var $author$project$DeliveredCharts$Stacked = 1;
var $author$project$DeliveredCharts$chartColors = _List_fromArray(
	['#4472C4', '#ED7D31', '#A5A5A5', '#FFC000', '#5B9BD5', '#70AD47', '#264478', '#9E480E']);
var $elm$core$Basics$modBy = _Basics_modBy;
var $author$project$DeliveredCharts$colorAt = function (i) {
	return A2(
		$elm$core$Maybe$withDefault,
		'#4472C4',
		$elm$core$List$head(
			A2(
				$elm$core$List$drop,
				A2(
					$elm$core$Basics$modBy,
					$elm$core$List$length($author$project$DeliveredCharts$chartColors),
					i),
				$author$project$DeliveredCharts$chartColors)));
};
var $elm$core$Basics$composeR = F3(
	function (f, g, x) {
		return g(
			f(x));
	});
var $author$project$DeliveredCharts$toEntry = function (row) {
	if (row.a7.j$ !== 3) {
		return $elm$core$Maybe$Nothing;
	} else {
		var delivered = A2(
			$elm$core$Maybe$map,
			function ($) {
				return $.f9;
			},
			row.eS);
		var prs = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.bD;
					},
					$elm$core$Basics$toFloat),
				delivered));
		var removed = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.jP;
						},
						$elm$core$Basics$toFloat)),
				delivered));
		var totalChange = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.kw;
						},
						$elm$core$Basics$toFloat)),
				delivered));
		var closed = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.bY;
					},
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.bD;
						},
						$elm$core$Basics$toFloat)),
				row.eS));
		var breakdown = row.cm.fn;
		var modifiedAdded = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.iu;
					},
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.e9;
						},
						$elm$core$Basics$toFloat)),
				breakdown));
		var newAdded = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.iX;
					},
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.e9;
						},
						$elm$core$Basics$toFloat)),
				breakdown));
		var productionAdded = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.jI;
					},
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.e9;
						},
						$elm$core$Basics$toFloat)),
				breakdown));
		var testAdded = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.kf;
					},
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.e9;
						},
						$elm$core$Basics$toFloat)),
				breakdown));
		var added = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					A2(
						$elm$core$Basics$composeR,
						function ($) {
							return $.e9;
						},
						$elm$core$Basics$toFloat)),
				delivered));
		return $elm$core$Maybe$Just(
			{
				e9: added,
				aK: (prs > 0) ? (added / prs) : 0,
				bY: closed,
				cI: modifiedAdded,
				cL: newAdded,
				cS: productionAdded,
				bD: prs,
				jP: removed,
				de: testAdded,
				kw: totalChange,
				di: row.cm.dh.kw,
				kG: row.a7.kG
			});
	}
};
var $author$project$DeliveredCharts$userEntries = function (rows) {
	return A2($elm$core$List$filterMap, $author$project$DeliveredCharts$toEntry, rows);
};
var $terezka$elm_charts$Internal$Helpers$Attribute = $elm$core$Basics$identity;
var $terezka$elm_charts$Internal$Svg$End = 0;
var $terezka$elm_charts$Chart$Attributes$alignRight = function (config) {
	return _Utils_update(
		config,
		{
			o: $elm$core$Maybe$Just(0)
		});
};
var $terezka$elm_charts$Chart$Attributes$attrs = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{g: v});
	};
};
var $terezka$elm_charts$Chart$Attributes$background = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{fe: v});
	};
};
var $terezka$elm_charts$Internal$Property$NotStacked = function (a) {
	return {$: 0, a: a};
};
var $terezka$elm_charts$Internal$Property$notStacked = F3(
	function (toY, interpolation, presentation) {
		return $terezka$elm_charts$Internal$Property$NotStacked(
			{
				hg: interpolation,
				jG: presentation,
				ch: toY,
				bL: toY,
				eW: $elm$core$Maybe$Nothing,
				kv: function (datum) {
					return A2(
						$elm$core$Maybe$withDefault,
						'N/A',
						A2(
							$elm$core$Maybe$map,
							$elm$core$String$fromFloat,
							toY(datum)));
				},
				e$: F2(
					function (_v0, _v1) {
						return _List_Nil;
					})
			});
	});
var $terezka$elm_charts$Chart$bar = function (y) {
	return A2(
		$terezka$elm_charts$Internal$Property$notStacked,
		A2($elm$core$Basics$composeR, y, $elm$core$Maybe$Just),
		_List_Nil);
};
var $terezka$elm_charts$Chart$BarsElement = F5(
	function (a, b, c, d, e) {
		return {$: 2, a: a, b: b, c: c, d: d, e: e};
	});
var $terezka$elm_charts$Chart$Indexed = function (a) {
	return {$: 0, a: a};
};
var $terezka$elm_charts$Internal$Helpers$apply = F2(
	function (attrs, _default) {
		var apply_ = F2(
			function (_v0, a) {
				var f = _v0;
				return f(a);
			});
		return A3($elm$core$List$foldl, apply_, _default, attrs);
	});
var $elm$svg$Svg$Attributes$class = _VirtualDom_attribute('class');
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
var $terezka$elm_charts$Internal$Produce$defaultBars = {l: false, gM: true, X: 0.1, jY: 0, jZ: 0, j6: 0.05, bm: $elm$core$Maybe$Nothing, bS: $elm$core$Maybe$Nothing};
var $terezka$elm_charts$Internal$Coordinates$Position = F4(
	function (x1, x2, y1, y2) {
		return {bm: x1, bS: x2, kQ: y1, dl: y2};
	});
var $terezka$elm_charts$Internal$Coordinates$foldPosition = F2(
	function (func, data) {
		var fold = F2(
			function (datum, posM) {
				if (!posM.$) {
					var pos = posM.a;
					return $elm$core$Maybe$Just(
						{
							bm: A2(
								$elm$core$Basics$min,
								func(datum).bm,
								pos.bm),
							bS: A2(
								$elm$core$Basics$max,
								func(datum).bS,
								pos.bS),
							kQ: A2(
								$elm$core$Basics$min,
								func(datum).kQ,
								pos.kQ),
							dl: A2(
								$elm$core$Basics$max,
								func(datum).dl,
								pos.dl)
						});
				} else {
					return $elm$core$Maybe$Just(
						func(datum));
				}
			});
		return A2(
			$elm$core$Maybe$withDefault,
			A4($terezka$elm_charts$Internal$Coordinates$Position, 0, 0, 0, 0),
			A3($elm$core$List$foldl, fold, $elm$core$Maybe$Nothing, data));
	});
var $elm$svg$Svg$trustedNode = _VirtualDom_nodeNS('http://www.w3.org/2000/svg');
var $elm$svg$Svg$g = $elm$svg$Svg$trustedNode('g');
var $terezka$elm_charts$Internal$Many$getMembers = function (_v0) {
	var _v1 = _v0.a;
	var x = _v1.a;
	var xs = _v1.b;
	return A2($elm$core$List$cons, x, xs);
};
var $terezka$elm_charts$Internal$Item$Rendered = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $terezka$elm_charts$Internal$Item$map = F2(
	function (func, _v0) {
		var meta = _v0.a;
		var item = _v0.b;
		return A2(
			$terezka$elm_charts$Internal$Item$Rendered,
			{
				U: meta.U,
				f6: func(meta.f6),
				hb: meta.hb,
				hi: meta.hi,
				O: meta.O,
				jG: meta.jG,
				ko: meta.ko,
				kv: meta.kv,
				bm: meta.bm,
				bS: meta.bS,
				ck: meta.ck
			},
			item);
	});
var $elm$svg$Svg$map = $elm$virtual_dom$VirtualDom$map;
var $terezka$elm_charts$Internal$Item$render = function (_v0) {
	var item = _v0.b;
	return item.aX(0);
};
var $terezka$elm_charts$Internal$Legend$BarLegend = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $terezka$elm_charts$Chart$Attributes$border = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{K: v});
	};
};
var $terezka$elm_charts$Chart$Attributes$color = function (v) {
	return function (config) {
		return (v === '') ? config : _Utils_update(
			config,
			{U: v});
	};
};
var $terezka$elm_charts$Internal$Helpers$pink = '#ea60df';
var $terezka$elm_charts$Internal$Svg$defaultBar = {g: _List_Nil, K: 'white', T: 0, U: $terezka$elm_charts$Internal$Helpers$pink, cp: $elm$core$Maybe$Nothing, g6: 0, g7: '', g8: 10, ao: 1, jY: 0, jZ: 0};
var $terezka$elm_charts$Chart$Attributes$roundBottom = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{jY: v});
	};
};
var $terezka$elm_charts$Chart$Attributes$roundTop = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{jZ: v});
	};
};
var $terezka$elm_charts$Internal$Property$toConfigs = function (property) {
	if (!property.$) {
		var config = property.a;
		return _List_fromArray(
			[config]);
	} else {
		var configs = property.a;
		return configs;
	}
};
var $terezka$elm_charts$Internal$Helpers$blue = '#12A5ED';
var $terezka$elm_charts$Internal$Helpers$brown = '#871c1c';
var $terezka$elm_charts$Internal$Helpers$green = '#71c614';
var $terezka$elm_charts$Internal$Helpers$moss = '#92b42c';
var $terezka$elm_charts$Internal$Helpers$orange = '#FF8400';
var $terezka$elm_charts$Internal$Helpers$purple = '#7b4dff';
var $terezka$elm_charts$Internal$Helpers$red = '#F5325B';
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
var $terezka$elm_charts$Internal$Helpers$toDefault = F3(
	function (_default, items, index) {
		var dict = $elm$core$Dict$fromList(
			A2($elm$core$List$indexedMap, $elm$core$Tuple$pair, items));
		var numOfItems = $elm$core$Dict$size(dict);
		var itemIndex = index % numOfItems;
		return A2(
			$elm$core$Maybe$withDefault,
			_default,
			A2($elm$core$Dict$get, itemIndex, dict));
	});
var $terezka$elm_charts$Internal$Helpers$turquoise = '#22d2ba';
var $terezka$elm_charts$Internal$Helpers$yellow = '#FFCA00';
var $terezka$elm_charts$Internal$Helpers$toDefaultColor = A2(
	$terezka$elm_charts$Internal$Helpers$toDefault,
	$terezka$elm_charts$Internal$Helpers$pink,
	_List_fromArray(
		[$terezka$elm_charts$Internal$Helpers$purple, $terezka$elm_charts$Internal$Helpers$pink, $terezka$elm_charts$Internal$Helpers$blue, $terezka$elm_charts$Internal$Helpers$green, $terezka$elm_charts$Internal$Helpers$red, $terezka$elm_charts$Internal$Helpers$yellow, $terezka$elm_charts$Internal$Helpers$turquoise, $terezka$elm_charts$Internal$Helpers$orange, $terezka$elm_charts$Internal$Helpers$moss, $terezka$elm_charts$Internal$Helpers$brown]));
var $terezka$elm_charts$Internal$Legend$toBarLegends = F3(
	function (elIndex, barsAttrs, properties) {
		var toBarConfig = function (attrs) {
			return A2($terezka$elm_charts$Internal$Helpers$apply, attrs, $terezka$elm_charts$Internal$Svg$defaultBar);
		};
		var barsConfig = A2($terezka$elm_charts$Internal$Helpers$apply, barsAttrs, $terezka$elm_charts$Internal$Produce$defaultBars);
		var toBarLegend = F2(
			function (colorIndex, prop) {
				var rounding = A2($elm$core$Basics$max, barsConfig.jZ, barsConfig.jY);
				var defaultName = 'Property #' + $elm$core$String$fromInt(colorIndex + 1);
				var defaultColor = $terezka$elm_charts$Internal$Helpers$toDefaultColor(colorIndex);
				var defaultAttrs = _List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$roundTop(rounding),
						$terezka$elm_charts$Chart$Attributes$roundBottom(rounding),
						$terezka$elm_charts$Chart$Attributes$color(defaultColor),
						$terezka$elm_charts$Chart$Attributes$border(defaultColor)
					]);
				var attrsOrg = _Utils_ap(defaultAttrs, prop.jG);
				var productOrg = toBarConfig(attrsOrg);
				var attrs = _Utils_eq(productOrg.K, defaultColor) ? _Utils_ap(
					attrsOrg,
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$Attributes$border(productOrg.U)
						])) : attrsOrg;
				return A2(
					$terezka$elm_charts$Internal$Legend$BarLegend,
					A2($elm$core$Maybe$withDefault, defaultName, prop.eW),
					attrs);
			});
		return A2(
			$elm$core$List$indexedMap,
			function (propIndex) {
				return toBarLegend(elIndex + propIndex);
			},
			A2($elm$core$List$concatMap, $terezka$elm_charts$Internal$Property$toConfigs, properties));
	});
var $terezka$elm_charts$Internal$Item$Bar = function (a) {
	return {$: 1, a: a};
};
var $terezka$elm_charts$Internal$Commands$Arc = F7(
	function (a, b, c, d, e, f, g) {
		return {$: 6, a: a, b: b, c: c, d: d, e: e, f: f, g: g};
	});
var $terezka$elm_charts$Internal$Commands$Line = F2(
	function (a, b) {
		return {$: 1, a: a, b: b};
	});
var $terezka$elm_charts$Internal$Commands$Move = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$core$Basics$abs = function (n) {
	return (n < 0) ? (-n) : n;
};
var $elm$core$Basics$clamp = F3(
	function (low, high, number) {
		return (_Utils_cmp(number, low) < 0) ? low : ((_Utils_cmp(number, high) > 0) ? high : number);
	});
var $elm$svg$Svg$Attributes$d = _VirtualDom_attribute('d');
var $terezka$elm_charts$Internal$Commands$joinCommands = function (commands) {
	return A2($elm$core$String$join, ' ', commands);
};
var $terezka$elm_charts$Internal$Commands$stringBoolInt = function (bool) {
	return bool ? '1' : '0';
};
var $terezka$elm_charts$Internal$Commands$stringPoint = function (_v0) {
	var x = _v0.a;
	var y = _v0.b;
	return $elm$core$String$fromFloat(x) + (' ' + $elm$core$String$fromFloat(y));
};
var $terezka$elm_charts$Internal$Commands$stringPoints = function (points) {
	return A2(
		$elm$core$String$join,
		',',
		A2($elm$core$List$map, $terezka$elm_charts$Internal$Commands$stringPoint, points));
};
var $terezka$elm_charts$Internal$Commands$stringCommand = function (command) {
	switch (command.$) {
		case 0:
			var x = command.a;
			var y = command.b;
			return 'M' + $terezka$elm_charts$Internal$Commands$stringPoint(
				_Utils_Tuple2(x, y));
		case 1:
			var x = command.a;
			var y = command.b;
			return 'L' + $terezka$elm_charts$Internal$Commands$stringPoint(
				_Utils_Tuple2(x, y));
		case 2:
			var cx1 = command.a;
			var cy1 = command.b;
			var cx2 = command.c;
			var cy2 = command.d;
			var x = command.e;
			var y = command.f;
			return 'C' + $terezka$elm_charts$Internal$Commands$stringPoints(
				_List_fromArray(
					[
						_Utils_Tuple2(cx1, cy1),
						_Utils_Tuple2(cx2, cy2),
						_Utils_Tuple2(x, y)
					]));
		case 3:
			var cx1 = command.a;
			var cy1 = command.b;
			var x = command.c;
			var y = command.d;
			return 'Q' + $terezka$elm_charts$Internal$Commands$stringPoints(
				_List_fromArray(
					[
						_Utils_Tuple2(cx1, cy1),
						_Utils_Tuple2(x, y)
					]));
		case 4:
			var cx1 = command.a;
			var cy1 = command.b;
			var x = command.c;
			var y = command.d;
			return 'Q' + $terezka$elm_charts$Internal$Commands$stringPoints(
				_List_fromArray(
					[
						_Utils_Tuple2(cx1, cy1),
						_Utils_Tuple2(x, y)
					]));
		case 5:
			var x = command.a;
			var y = command.b;
			return 'T' + $terezka$elm_charts$Internal$Commands$stringPoint(
				_Utils_Tuple2(x, y));
		case 6:
			var rx = command.a;
			var ry = command.b;
			var xAxisRotation = command.c;
			var largeArcFlag = command.d;
			var sweepFlag = command.e;
			var x = command.f;
			var y = command.g;
			return 'A ' + $terezka$elm_charts$Internal$Commands$joinCommands(
				_List_fromArray(
					[
						$terezka$elm_charts$Internal$Commands$stringPoint(
						_Utils_Tuple2(rx, ry)),
						$elm$core$String$fromInt(xAxisRotation),
						$terezka$elm_charts$Internal$Commands$stringBoolInt(largeArcFlag),
						$terezka$elm_charts$Internal$Commands$stringBoolInt(sweepFlag),
						$terezka$elm_charts$Internal$Commands$stringPoint(
						_Utils_Tuple2(x, y))
					]));
		default:
			return 'Z';
	}
};
var $terezka$elm_charts$Internal$Commands$Close = {$: 7};
var $terezka$elm_charts$Internal$Commands$CubicBeziers = F6(
	function (a, b, c, d, e, f) {
		return {$: 2, a: a, b: b, c: c, d: d, e: e, f: f};
	});
var $terezka$elm_charts$Internal$Commands$CubicBeziersShort = F4(
	function (a, b, c, d) {
		return {$: 3, a: a, b: b, c: c, d: d};
	});
var $terezka$elm_charts$Internal$Commands$QuadraticBeziers = F4(
	function (a, b, c, d) {
		return {$: 4, a: a, b: b, c: c, d: d};
	});
var $terezka$elm_charts$Internal$Commands$QuadraticBeziersShort = F2(
	function (a, b) {
		return {$: 5, a: a, b: b};
	});
var $terezka$elm_charts$Internal$Coordinates$innerLength = function (axis) {
	return A2($elm$core$Basics$max, 1, (axis.z - axis.hL) - axis.hK);
};
var $terezka$elm_charts$Internal$Coordinates$innerWidth = function (plane) {
	return $terezka$elm_charts$Internal$Coordinates$innerLength(plane.e4);
};
var $terezka$elm_charts$Internal$Coordinates$range = function (axis) {
	var diff = axis.ef - axis.ac;
	return (diff > 0) ? diff : 1;
};
var $terezka$elm_charts$Internal$Coordinates$scaleSVGX = F2(
	function (plane, value) {
		var range_ = $terezka$elm_charts$Internal$Coordinates$range(plane.e4);
		return ((plane.e4.f ? (range_ - value) : value) * $terezka$elm_charts$Internal$Coordinates$innerWidth(plane)) / range_;
	});
var $terezka$elm_charts$Internal$Coordinates$toSVGX = F2(
	function (plane, value) {
		return A2($terezka$elm_charts$Internal$Coordinates$scaleSVGX, plane, value - plane.e4.ac) + plane.e4.hL;
	});
var $terezka$elm_charts$Internal$Coordinates$innerHeight = function (plane) {
	return $terezka$elm_charts$Internal$Coordinates$innerLength(plane.ck);
};
var $terezka$elm_charts$Internal$Coordinates$scaleSVGY = F2(
	function (plane, value) {
		var range_ = $terezka$elm_charts$Internal$Coordinates$range(plane.ck);
		return ((plane.ck.f ? (range_ - value) : value) * $terezka$elm_charts$Internal$Coordinates$innerHeight(plane)) / range_;
	});
var $terezka$elm_charts$Internal$Coordinates$toSVGY = F2(
	function (plane, value) {
		return A2($terezka$elm_charts$Internal$Coordinates$scaleSVGY, plane, plane.ck.ef - value) + plane.ck.hL;
	});
var $terezka$elm_charts$Internal$Commands$translate = F2(
	function (plane, command) {
		switch (command.$) {
			case 0:
				var x = command.a;
				var y = command.b;
				return A2(
					$terezka$elm_charts$Internal$Commands$Move,
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y));
			case 1:
				var x = command.a;
				var y = command.b;
				return A2(
					$terezka$elm_charts$Internal$Commands$Line,
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y));
			case 2:
				var cx1 = command.a;
				var cy1 = command.b;
				var cx2 = command.c;
				var cy2 = command.d;
				var x = command.e;
				var y = command.f;
				return A6(
					$terezka$elm_charts$Internal$Commands$CubicBeziers,
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, cx1),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, cy1),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, cx2),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, cy2),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y));
			case 3:
				var cx1 = command.a;
				var cy1 = command.b;
				var x = command.c;
				var y = command.d;
				return A4(
					$terezka$elm_charts$Internal$Commands$CubicBeziersShort,
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, cx1),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, cy1),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y));
			case 4:
				var cx1 = command.a;
				var cy1 = command.b;
				var x = command.c;
				var y = command.d;
				return A4(
					$terezka$elm_charts$Internal$Commands$QuadraticBeziers,
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, cx1),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, cy1),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y));
			case 5:
				var x = command.a;
				var y = command.b;
				return A2(
					$terezka$elm_charts$Internal$Commands$QuadraticBeziersShort,
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y));
			case 6:
				var rx = command.a;
				var ry = command.b;
				var xAxisRotation = command.c;
				var largeArcFlag = command.d;
				var sweepFlag = command.e;
				var x = command.f;
				var y = command.g;
				return A7(
					$terezka$elm_charts$Internal$Commands$Arc,
					rx,
					ry,
					xAxisRotation,
					largeArcFlag,
					sweepFlag,
					A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x),
					A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y));
			default:
				return $terezka$elm_charts$Internal$Commands$Close;
		}
	});
var $terezka$elm_charts$Internal$Commands$description = F2(
	function (plane, commands) {
		return $terezka$elm_charts$Internal$Commands$joinCommands(
			A2(
				$elm$core$List$map,
				A2(
					$elm$core$Basics$composeR,
					$terezka$elm_charts$Internal$Commands$translate(plane),
					$terezka$elm_charts$Internal$Commands$stringCommand),
				commands));
	});
var $elm$svg$Svg$Attributes$fill = _VirtualDom_attribute('fill');
var $elm$svg$Svg$Attributes$fillOpacity = _VirtualDom_attribute('fill-opacity');
var $elm$svg$Svg$path = $elm$svg$Svg$trustedNode('path');
var $terezka$elm_charts$Internal$Coordinates$scaleCartesianX = F2(
	function (plane, value) {
		return (value * $terezka$elm_charts$Internal$Coordinates$range(plane.e4)) / $terezka$elm_charts$Internal$Coordinates$innerWidth(plane);
	});
var $terezka$elm_charts$Internal$Coordinates$scaleCartesianY = F2(
	function (plane, value) {
		return (value * $terezka$elm_charts$Internal$Coordinates$range(plane.ck)) / $terezka$elm_charts$Internal$Coordinates$innerHeight(plane);
	});
var $elm$svg$Svg$Attributes$stroke = _VirtualDom_attribute('stroke');
var $elm$svg$Svg$Attributes$strokeOpacity = _VirtualDom_attribute('stroke-opacity');
var $elm$svg$Svg$Attributes$strokeWidth = _VirtualDom_attribute('stroke-width');
var $elm$svg$Svg$circle = $elm$svg$Svg$trustedNode('circle');
var $elm$svg$Svg$Attributes$cx = _VirtualDom_attribute('cx');
var $elm$svg$Svg$Attributes$cy = _VirtualDom_attribute('cy');
var $elm$svg$Svg$defs = $elm$svg$Svg$trustedNode('defs');
var $elm$svg$Svg$Attributes$height = _VirtualDom_attribute('height');
var $elm$svg$Svg$Attributes$id = _VirtualDom_attribute('id');
var $elm$svg$Svg$line = $elm$svg$Svg$trustedNode('line');
var $elm$svg$Svg$linearGradient = $elm$svg$Svg$trustedNode('linearGradient');
var $elm$svg$Svg$Attributes$offset = _VirtualDom_attribute('offset');
var $elm$svg$Svg$pattern = $elm$svg$Svg$trustedNode('pattern');
var $elm$svg$Svg$Attributes$patternTransform = _VirtualDom_attribute('patternTransform');
var $elm$svg$Svg$Attributes$patternUnits = _VirtualDom_attribute('patternUnits');
var $elm$svg$Svg$Attributes$r = _VirtualDom_attribute('r');
var $elm$svg$Svg$stop = $elm$svg$Svg$trustedNode('stop');
var $elm$svg$Svg$Attributes$stopColor = _VirtualDom_attribute('stop-color');
var $elm$svg$Svg$Attributes$width = _VirtualDom_attribute('width');
var $elm$svg$Svg$Attributes$x1 = _VirtualDom_attribute('x1');
var $elm$svg$Svg$Attributes$x2 = _VirtualDom_attribute('x2');
var $elm$svg$Svg$Attributes$y = _VirtualDom_attribute('y');
var $elm$svg$Svg$Attributes$y1 = _VirtualDom_attribute('y1');
var $elm$svg$Svg$Attributes$y2 = _VirtualDom_attribute('y2');
var $terezka$elm_charts$Internal$Svg$toPattern = F2(
	function (defaultColor, design) {
		var toPatternId = function (props) {
			return A3(
				$elm$core$String$replace,
				'(',
				'-',
				A3(
					$elm$core$String$replace,
					')',
					'-',
					A3(
						$elm$core$String$replace,
						'.',
						'-',
						A3(
							$elm$core$String$replace,
							',',
							'-',
							A3(
								$elm$core$String$replace,
								' ',
								'-',
								A2(
									$elm$core$String$join,
									'-',
									_Utils_ap(
										_List_fromArray(
											[
												'elm-charts__pattern',
												function () {
												switch (design.$) {
													case 0:
														return 'striped';
													case 1:
														return 'dotted';
													default:
														return 'gradient';
												}
											}()
											]),
										props)))))));
		};
		var toPatternDefs = F4(
			function (id, spacing, rotate, inside) {
				return A2(
					$elm$svg$Svg$defs,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$svg$Svg$pattern,
							_List_fromArray(
								[
									$elm$svg$Svg$Attributes$id(id),
									$elm$svg$Svg$Attributes$patternUnits('userSpaceOnUse'),
									$elm$svg$Svg$Attributes$width(
									$elm$core$String$fromFloat(spacing)),
									$elm$svg$Svg$Attributes$height(
									$elm$core$String$fromFloat(spacing)),
									$elm$svg$Svg$Attributes$patternTransform(
									'rotate(' + ($elm$core$String$fromFloat(rotate) + ')'))
								]),
							_List_fromArray(
								[inside]))
						]));
			});
		var _v0 = function () {
			switch (design.$) {
				case 0:
					var edits = design.a;
					var config = A2(
						$terezka$elm_charts$Internal$Helpers$apply,
						edits,
						{U: defaultColor, w: 45, j6: 4, kM: 3});
					var theId = toPatternId(
						_List_fromArray(
							[
								config.U,
								$elm$core$String$fromFloat(config.kM),
								$elm$core$String$fromFloat(config.j6),
								$elm$core$String$fromFloat(config.w)
							]));
					return _Utils_Tuple2(
						A4(
							toPatternDefs,
							theId,
							config.j6,
							config.w,
							A2(
								$elm$svg$Svg$line,
								_List_fromArray(
									[
										$elm$svg$Svg$Attributes$x1('0'),
										$elm$svg$Svg$Attributes$y('0'),
										$elm$svg$Svg$Attributes$x2('0'),
										$elm$svg$Svg$Attributes$y2(
										$elm$core$String$fromFloat(config.j6)),
										$elm$svg$Svg$Attributes$stroke(config.U),
										$elm$svg$Svg$Attributes$strokeWidth(
										$elm$core$String$fromFloat(config.kM))
									]),
								_List_Nil)),
						theId);
				case 1:
					var edits = design.a;
					var config = A2(
						$terezka$elm_charts$Internal$Helpers$apply,
						edits,
						{U: defaultColor, w: 45, j6: 4, kM: 3});
					var theId = toPatternId(
						_List_fromArray(
							[
								config.U,
								$elm$core$String$fromFloat(config.kM),
								$elm$core$String$fromFloat(config.j6),
								$elm$core$String$fromFloat(config.w)
							]));
					return _Utils_Tuple2(
						A4(
							toPatternDefs,
							theId,
							config.j6,
							config.w,
							A2(
								$elm$svg$Svg$circle,
								_List_fromArray(
									[
										$elm$svg$Svg$Attributes$fill(config.U),
										$elm$svg$Svg$Attributes$cx(
										$elm$core$String$fromFloat(config.kM / 3)),
										$elm$svg$Svg$Attributes$cy(
										$elm$core$String$fromFloat(config.kM / 3)),
										$elm$svg$Svg$Attributes$r(
										$elm$core$String$fromFloat(config.kM / 3))
									]),
								_List_Nil)),
						theId);
				default:
					var edits = design.a;
					var colors = _Utils_eq(edits, _List_Nil) ? _List_fromArray(
						[defaultColor, 'white']) : edits;
					var theId = toPatternId(colors);
					var totalColors = $elm$core$List$length(colors);
					var toPercentage = function (i) {
						return (i * 100) / (totalColors - 1);
					};
					var toStop = F2(
						function (i, c) {
							return A2(
								$elm$svg$Svg$stop,
								_List_fromArray(
									[
										$elm$svg$Svg$Attributes$offset(
										$elm$core$String$fromFloat(
											toPercentage(i)) + '%'),
										$elm$svg$Svg$Attributes$stopColor(c)
									]),
								_List_Nil);
						});
					return _Utils_Tuple2(
						A2(
							$elm$svg$Svg$defs,
							_List_Nil,
							_List_fromArray(
								[
									A2(
									$elm$svg$Svg$linearGradient,
									_List_fromArray(
										[
											$elm$svg$Svg$Attributes$id(theId),
											$elm$svg$Svg$Attributes$x1('0'),
											$elm$svg$Svg$Attributes$x2('0'),
											$elm$svg$Svg$Attributes$y1('0'),
											$elm$svg$Svg$Attributes$y2('1')
										]),
									A2($elm$core$List$indexedMap, toStop, colors))
								])),
						theId);
			}
		}();
		var patternDefs = _v0.a;
		var patternId = _v0.b;
		return _Utils_Tuple2(patternDefs, 'url(#' + (patternId + ')'));
	});
var $elm$virtual_dom$VirtualDom$mapAttribute = _VirtualDom_mapAttribute;
var $elm$html$Html$Attributes$map = $elm$virtual_dom$VirtualDom$mapAttribute;
var $terezka$elm_charts$Internal$Svg$withAttrs = F3(
	function (attrs, toEl, defaultAttrs) {
		return toEl(
			_Utils_ap(
				defaultAttrs,
				A2(
					$elm$core$List$map,
					$elm$html$Html$Attributes$map($elm$core$Basics$never),
					attrs)));
	});
var $elm$svg$Svg$Attributes$clipPath = _VirtualDom_attribute('clip-path');
var $terezka$elm_charts$Internal$Coordinates$toId = function (plane) {
	var numToStr = A2(
		$elm$core$Basics$composeR,
		$elm$core$String$fromFloat,
		A2($elm$core$String$replace, '.', '-'));
	return A2(
		$elm$core$String$join,
		'_',
		_List_fromArray(
			[
				'elm-charts__id',
				numToStr(plane.e4.z),
				numToStr(plane.e4.ac),
				numToStr(plane.e4.ef),
				numToStr(plane.e4.hL),
				numToStr(plane.e4.hK),
				numToStr(plane.ck.z),
				numToStr(plane.ck.ac),
				numToStr(plane.ck.ef),
				numToStr(plane.ck.hL),
				numToStr(plane.ck.hK)
			]));
};
var $terezka$elm_charts$Internal$Svg$withinChartArea = function (plane) {
	return $elm$svg$Svg$Attributes$clipPath(
		'url(#' + ($terezka$elm_charts$Internal$Coordinates$toId(plane) + ')'));
};
var $terezka$elm_charts$Internal$Svg$bar = F3(
	function (plane, config, point) {
		var viewBar = F6(
			function (fill, fillOpacity, border, borderWidth, strokeOpacity, cmds) {
				return A4(
					$terezka$elm_charts$Internal$Svg$withAttrs,
					config.g,
					$elm$svg$Svg$path,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$class('elm-charts__bar'),
							$elm$svg$Svg$Attributes$fill(fill),
							$elm$svg$Svg$Attributes$fillOpacity(
							$elm$core$String$fromFloat(fillOpacity)),
							$elm$svg$Svg$Attributes$stroke(border),
							$elm$svg$Svg$Attributes$strokeWidth(
							$elm$core$String$fromFloat(borderWidth)),
							$elm$svg$Svg$Attributes$strokeOpacity(
							$elm$core$String$fromFloat(strokeOpacity)),
							$elm$svg$Svg$Attributes$d(
							A2($terezka$elm_charts$Internal$Commands$description, plane, cmds)),
							$terezka$elm_charts$Internal$Svg$withinChartArea(plane)
						]),
					_List_Nil);
			});
		var highlightColor = (config.g7 === '') ? config.U : config.g7;
		var borderWidthCarY = A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, config.T / 2);
		var highlightWidthCarY = borderWidthCarY + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, config.g8 / 2);
		var borderWidthCarX = A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, config.T / 2);
		var highlightWidthCarX = borderWidthCarX + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, config.g8 / 2);
		var pos = {
			bm: A2($elm$core$Basics$min, point.bm, point.bS) + borderWidthCarX,
			bS: A2($elm$core$Basics$max, point.bm, point.bS) - borderWidthCarX,
			kQ: A2($elm$core$Basics$min, point.kQ, point.dl) + borderWidthCarY,
			dl: A2($elm$core$Basics$max, point.kQ, point.dl) - borderWidthCarY
		};
		var height = $elm$core$Basics$abs(pos.dl - pos.kQ);
		var highlightPos = {bm: pos.bm - highlightWidthCarX, bS: pos.bS + highlightWidthCarX, kQ: pos.kQ - highlightWidthCarY, dl: pos.dl + highlightWidthCarY};
		var width = $elm$core$Basics$abs(pos.bS - pos.bm);
		var roundingBottom = (A2($terezka$elm_charts$Internal$Coordinates$scaleSVGX, plane, width) * 0.5) * A3($elm$core$Basics$clamp, 0, 1, config.jY);
		var radiusBottomX = A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, roundingBottom);
		var radiusBottomY = A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, roundingBottom);
		var roundingTop = (A2($terezka$elm_charts$Internal$Coordinates$scaleSVGX, plane, width) * 0.5) * A3($elm$core$Basics$clamp, 0, 1, config.jZ);
		var radiusTopX = A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, roundingTop);
		var radiusTopY = A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, roundingTop);
		var _v0 = ((((height - (radiusTopY * 0.8)) - (radiusBottomY * 0.8)) <= 0) || (((width - (radiusTopX * 0.8)) - (radiusBottomX * 0.8)) <= 0)) ? _Utils_Tuple2(0, 0) : _Utils_Tuple2(config.jZ, config.jY);
		var roundTop = _v0.a;
		var roundBottom = _v0.b;
		var _v1 = function () {
			if (_Utils_eq(pos.kQ, pos.dl)) {
				return _Utils_Tuple2(_List_Nil, _List_Nil);
			} else {
				var _v2 = _Utils_Tuple2(roundTop > 0, roundBottom > 0);
				if (!_v2.a) {
					if (!_v2.b) {
						return _Utils_Tuple2(
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Commands$Move, pos.bm, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.kQ)
								]),
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Commands$Move, highlightPos.bm, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bm, highlightPos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bS, highlightPos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bS, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.kQ)
								]));
					} else {
						return _Utils_Tuple2(
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Commands$Move, pos.bm + radiusBottomX, pos.kQ),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, true, pos.bm, pos.kQ + radiusBottomY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.kQ + radiusBottomY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, true, pos.bS - radiusBottomX, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm + radiusBottomX, pos.kQ)
								]),
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Commands$Move, highlightPos.bm + radiusBottomX, highlightPos.kQ),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, true, highlightPos.bm, highlightPos.kQ + radiusBottomY),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bm, highlightPos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bS, highlightPos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bS, highlightPos.kQ + radiusBottomY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, true, highlightPos.bS - radiusBottomX, highlightPos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bm + radiusBottomX, highlightPos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS - radiusBottomX, pos.kQ),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, false, pos.bS, pos.kQ + radiusBottomY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.kQ + radiusBottomY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.kQ)
								]));
					}
				} else {
					if (!_v2.b) {
						return _Utils_Tuple2(
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Commands$Move, pos.bm, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.dl - radiusTopY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, true, pos.bm + radiusTopX, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS - radiusTopX, pos.dl),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, true, pos.bS, pos.dl - radiusTopY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.kQ)
								]),
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Commands$Move, highlightPos.bm, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bm, highlightPos.dl - radiusTopY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, true, highlightPos.bm + radiusTopX, highlightPos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bS - radiusTopX, highlightPos.dl),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, true, highlightPos.bS, highlightPos.dl - radiusTopY),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bS, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.dl - radiusTopY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, false, pos.bS - radiusTopX, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm + radiusTopX, pos.dl),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, false, pos.bm, pos.dl - radiusTopY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.kQ)
								]));
					} else {
						return _Utils_Tuple2(
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Commands$Move, pos.bm + radiusBottomX, pos.kQ),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, true, pos.bm, pos.kQ + radiusBottomY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.dl - radiusTopY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, true, pos.bm + radiusTopX, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS - radiusTopX, pos.dl),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, true, pos.bS, pos.dl - radiusTopY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.kQ + radiusBottomY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, true, pos.bS - radiusBottomX, pos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm + radiusBottomX, pos.kQ)
								]),
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Commands$Move, highlightPos.bm + radiusBottomX, highlightPos.kQ),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, true, highlightPos.bm, highlightPos.kQ + radiusBottomY),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bm, highlightPos.dl - radiusTopY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, true, highlightPos.bm + radiusTopX, highlightPos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bS - radiusTopX, highlightPos.dl),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, true, highlightPos.bS, highlightPos.dl - radiusTopY),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bS, highlightPos.kQ + radiusBottomY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, true, highlightPos.bS - radiusBottomX, highlightPos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, highlightPos.bm + radiusBottomX, highlightPos.kQ),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS - radiusBottomX, pos.kQ),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingBottom, roundingBottom, -45, false, false, pos.bS, pos.kQ + radiusBottomY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.dl - radiusTopY),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, false, pos.bS - radiusTopX, pos.dl),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm + radiusTopX, pos.dl),
									A7($terezka$elm_charts$Internal$Commands$Arc, roundingTop, roundingTop, -45, false, false, pos.bm, pos.dl - radiusTopY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bm, pos.kQ + radiusBottomY),
									A2($terezka$elm_charts$Internal$Commands$Line, pos.bS, pos.kQ)
								]));
					}
				}
			}
		}();
		var commands = _v1.a;
		var highlightCommands = _v1.b;
		var viewAuraBar = function (fill) {
			return (!config.g6) ? A6(viewBar, fill, config.ao, config.K, config.T, 1, commands) : A2(
				$elm$svg$Svg$g,
				_List_fromArray(
					[
						$elm$svg$Svg$Attributes$class('elm-charts__bar-with-highlight')
					]),
				_List_fromArray(
					[
						A6(viewBar, highlightColor, config.g6, 'transparent', 0, 0, highlightCommands),
						A6(viewBar, fill, config.ao, config.K, config.T, 1, commands)
					]));
		};
		var _v3 = config.cp;
		if (_v3.$ === 1) {
			return viewAuraBar(config.U);
		} else {
			var design = _v3.a;
			var _v4 = A2($terezka$elm_charts$Internal$Svg$toPattern, config.U, design);
			var patternDefs = _v4.a;
			var fill = _v4.b;
			return A2(
				$elm$svg$Svg$g,
				_List_fromArray(
					[
						$elm$svg$Svg$Attributes$class('elm-charts__bar-with-pattern')
					]),
				_List_fromArray(
					[
						patternDefs,
						viewAuraBar(fill)
					]));
		}
	});
var $terezka$elm_charts$Internal$Coordinates$convertX = F3(
	function (topLevel, plane, x) {
		return topLevel.e4.ac + ($terezka$elm_charts$Internal$Coordinates$range(topLevel.e4) * ((x - plane.e4.ac) / $terezka$elm_charts$Internal$Coordinates$range(plane.e4)));
	});
var $terezka$elm_charts$Internal$Coordinates$convertY = F3(
	function (topLevel, plane, y) {
		return topLevel.ck.ac + ($terezka$elm_charts$Internal$Coordinates$range(topLevel.ck) * ((y - plane.ck.ac) / $terezka$elm_charts$Internal$Coordinates$range(plane.ck)));
	});
var $terezka$elm_charts$Internal$Coordinates$convertPos = F3(
	function (topLevel, plane, pos) {
		return {
			bm: A3($terezka$elm_charts$Internal$Coordinates$convertX, topLevel, plane, pos.bm),
			bS: A3($terezka$elm_charts$Internal$Coordinates$convertX, topLevel, plane, pos.bS),
			kQ: A3($terezka$elm_charts$Internal$Coordinates$convertY, topLevel, plane, pos.kQ),
			dl: A3($terezka$elm_charts$Internal$Coordinates$convertY, topLevel, plane, pos.dl)
		};
	});
var $terezka$elm_charts$Internal$Item$getLimits = function (_v0) {
	var item = _v0.b;
	return item.E;
};
var $terezka$elm_charts$Internal$Item$getPosition = function (_v0) {
	var item = _v0.b;
	return item.A;
};
var $terezka$elm_charts$Internal$Produce$toBin = F5(
	function (barsConfig, index, prevM, curr, nextM) {
		var _v0 = _Utils_Tuple2(barsConfig.bm, barsConfig.bS);
		if (_v0.a.$ === 1) {
			if (_v0.b.$ === 1) {
				var _v1 = _v0.a;
				var _v2 = _v0.b;
				return {f6: curr, dS: (index + 1) + 0.5, dc: (index + 1) - 0.5};
			} else {
				var _v8 = _v0.a;
				var toX2 = _v0.b.a;
				var _v9 = _Utils_Tuple2(prevM, nextM);
				if (!_v9.a.$) {
					var prev = _v9.a.a;
					return {
						f6: curr,
						dS: toX2(curr),
						dc: toX2(prev)
					};
				} else {
					if (!_v9.b.$) {
						var _v10 = _v9.a;
						var next = _v9.b.a;
						return {
							f6: curr,
							dS: toX2(curr),
							dc: toX2(curr) - (toX2(next) - toX2(curr))
						};
					} else {
						var _v11 = _v9.a;
						var _v12 = _v9.b;
						return {
							f6: curr,
							dS: toX2(curr),
							dc: toX2(curr) - 1
						};
					}
				}
			}
		} else {
			if (_v0.b.$ === 1) {
				var toX1 = _v0.a.a;
				var _v3 = _v0.b;
				var _v4 = _Utils_Tuple2(prevM, nextM);
				if (!_v4.b.$) {
					var next = _v4.b.a;
					return {
						f6: curr,
						dS: toX1(next),
						dc: toX1(curr)
					};
				} else {
					if (!_v4.a.$) {
						var prev = _v4.a.a;
						var _v5 = _v4.b;
						return {
							f6: curr,
							dS: toX1(curr) + (toX1(curr) - toX1(prev)),
							dc: toX1(curr)
						};
					} else {
						var _v6 = _v4.a;
						var _v7 = _v4.b;
						return {
							f6: curr,
							dS: toX1(curr) + 1,
							dc: toX1(curr)
						};
					}
				}
			} else {
				var toX1 = _v0.a.a;
				var toX2 = _v0.b.a;
				return {
					f6: curr,
					dS: toX2(curr),
					dc: toX1(curr)
				};
			}
		}
	});
var $terezka$elm_charts$Internal$Produce$toDefaultName = F2(
	function (ids, name) {
		return A2(
			$elm$core$Maybe$withDefault,
			'Property #' + $elm$core$String$fromInt(ids.e7 + 1),
			name);
	});
var $terezka$elm_charts$Internal$Item$tooltip = function (_v0) {
	var item = _v0.b;
	return item.ku(0);
};
var $terezka$elm_charts$Internal$Produce$tooltipRow = F3(
	function (color, title, text) {
		return A2(
			$elm$html$Html$tr,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$td,
					_List_fromArray(
						[
							A2($elm$html$Html$Attributes$style, 'color', color),
							A2($elm$html$Html$Attributes$style, 'padding', '0'),
							A2($elm$html$Html$Attributes$style, 'padding-right', '3px')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(title + ':')
						])),
					A2(
					$elm$html$Html$td,
					_List_fromArray(
						[
							A2($elm$html$Html$Attributes$style, 'text-align', 'right'),
							A2($elm$html$Html$Attributes$style, 'padding', '0')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(text)
						]))
				]));
	});
var $elm$core$List$unzip = function (pairs) {
	var step = F2(
		function (_v0, _v1) {
			var x = _v0.a;
			var y = _v0.b;
			var xs = _v1.a;
			var ys = _v1.b;
			return _Utils_Tuple2(
				A2($elm$core$List$cons, x, xs),
				A2($elm$core$List$cons, y, ys));
		});
	return A3(
		$elm$core$List$foldr,
		step,
		_Utils_Tuple2(_List_Nil, _List_Nil),
		pairs);
};
var $terezka$elm_charts$Internal$Produce$updateBorder = F2(
	function (defaultColor, product) {
		return _Utils_eq(product.K, defaultColor) ? _Utils_update(
			product,
			{K: product.U}) : product;
	});
var $terezka$elm_charts$Internal$Produce$updateColorIfGradientIsSet = F2(
	function (defaultColor, product) {
		var _v0 = product.cp;
		if (((!_v0.$) && (_v0.a.$ === 2)) && _v0.a.a.b) {
			var _v1 = _v0.a.a;
			var first = _v1.a;
			return _Utils_eq(product.U, defaultColor) ? _Utils_update(
				product,
				{U: first}) : product;
		} else {
			return product;
		}
	});
var $terezka$elm_charts$Internal$Helpers$withFirst = F2(
	function (xs, func) {
		if (xs.b) {
			var x = xs.a;
			var rest = xs.b;
			return $elm$core$Maybe$Just(
				A2(func, x, rest));
		} else {
			return $elm$core$Maybe$Nothing;
		}
	});
var $terezka$elm_charts$Internal$Helpers$withSurround = F2(
	function (all, func) {
		var fold = F4(
			function (index, prev, acc, list) {
				fold:
				while (true) {
					if (list.b) {
						if (list.b.b) {
							var a = list.a;
							var _v1 = list.b;
							var b = _v1.a;
							var rest = _v1.b;
							var $temp$index = index + 1,
								$temp$prev = $elm$core$Maybe$Just(a),
								$temp$acc = _Utils_ap(
								acc,
								_List_fromArray(
									[
										A4(
										func,
										index,
										prev,
										a,
										$elm$core$Maybe$Just(b))
									])),
								$temp$list = A2($elm$core$List$cons, b, rest);
							index = $temp$index;
							prev = $temp$prev;
							acc = $temp$acc;
							list = $temp$list;
							continue fold;
						} else {
							var a = list.a;
							return _Utils_ap(
								acc,
								_List_fromArray(
									[
										A4(func, index, prev, a, $elm$core$Maybe$Nothing)
									]));
						}
					} else {
						return acc;
					}
				}
			});
		return A4(fold, 0, $elm$core$Maybe$Nothing, _List_Nil, all);
	});
var $terezka$elm_charts$Internal$Produce$toBarSeries = F4(
	function (elementIndex, barsAttrs, properties, data) {
		var barsConfig = A2($terezka$elm_charts$Internal$Helpers$apply, barsAttrs, $terezka$elm_charts$Internal$Produce$defaultBars);
		var numOfStacks = barsConfig.gM ? $elm$core$List$length(properties) : 1;
		var forEachDataPoint = F7(
			function (absoluteIndex, stackSeriesConfigIndex, barSeriesConfigIndex, numOfBarsInStack, barSeriesConfig, dataIndex, bin) {
				var ySum = barSeriesConfig.bL(bin.f6);
				var y = barSeriesConfig.ch(bin.f6);
				var start = bin.dc;
				var minY = (numOfBarsInStack > 1) ? $elm$core$Basics$max(0) : $elm$core$Basics$identity;
				var y1 = minY(
					A2($elm$core$Maybe$withDefault, 0, ySum) - A2($elm$core$Maybe$withDefault, 0, y));
				var y2 = minY(
					A2($elm$core$Maybe$withDefault, 0, ySum));
				var isSingle = numOfBarsInStack === 1;
				var identification = {e7: absoluteIndex, dN: dataIndex, ge: elementIndex, j3: barSeriesConfigIndex, j7: stackSeriesConfigIndex};
				var isBottom = _Utils_eq(identification.j3, numOfBarsInStack - 1);
				var roundBottom = (isSingle || isBottom) ? barsConfig.jY : 0;
				var isTop = !identification.j3;
				var roundTop = (isSingle || isTop) ? barsConfig.jZ : 0;
				var end = bin.dS;
				var length = end - start;
				var margin = length * barsConfig.X;
				var spacing = length * barsConfig.j6;
				var width = ((length - (margin * 2)) - ((numOfStacks - 1) * spacing)) / numOfStacks;
				var offset = barsConfig.gM ? ((identification.j7 * width) + (identification.j7 * spacing)) : 0;
				var x1 = (start + margin) + offset;
				var x2 = ((start + margin) + offset) + width;
				var position = {bm: x1, bS: x2, kQ: y1, dl: y2};
				var limits = {
					bm: start,
					bS: end,
					kQ: A2($elm$core$Basics$min, y1, y2),
					dl: A2($elm$core$Basics$max, y1, y2)
				};
				var defaultColor = $terezka$elm_charts$Internal$Helpers$toDefaultColor(identification.e7);
				var basicAttributes = _List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$roundTop(roundTop),
						$terezka$elm_charts$Chart$Attributes$roundBottom(roundBottom),
						$terezka$elm_charts$Chart$Attributes$color(defaultColor),
						$terezka$elm_charts$Chart$Attributes$border(defaultColor)
					]);
				var barPresentationConfig = A2(
					$terezka$elm_charts$Internal$Produce$updateBorder,
					defaultColor,
					A2(
						$terezka$elm_charts$Internal$Produce$updateColorIfGradientIsSet,
						defaultColor,
						A2(
							$terezka$elm_charts$Internal$Helpers$apply,
							_Utils_ap(
								basicAttributes,
								_Utils_ap(
									barSeriesConfig.jG,
									A2(barSeriesConfig.e$, identification, bin.f6))),
							$terezka$elm_charts$Internal$Svg$defaultBar)));
				return _Utils_Tuple2(
					limits,
					F2(
						function (topLevel, localPlane) {
							return A2(
								$terezka$elm_charts$Internal$Item$Rendered,
								{
									U: barPresentationConfig.U,
									f6: bin.f6,
									hb: identification,
									hi: !_Utils_eq(y, $elm$core$Maybe$Nothing),
									O: barSeriesConfig.eW,
									jG: $terezka$elm_charts$Internal$Item$Bar(barPresentationConfig),
									ko: $elm$core$Basics$identity,
									kv: barSeriesConfig.kv(bin.f6),
									bm: start,
									bS: end,
									ck: A2($elm$core$Maybe$withDefault, 0, y)
								},
								{
									E: limits,
									hm: A3($terezka$elm_charts$Internal$Coordinates$convertPos, topLevel, localPlane, limits),
									hp: localPlane,
									jx: topLevel,
									A: position,
									jA: A3($terezka$elm_charts$Internal$Coordinates$convertPos, topLevel, localPlane, position),
									aX: function (_v11) {
										return A3($terezka$elm_charts$Internal$Svg$bar, localPlane, barPresentationConfig, position);
									},
									ku: function (_v12) {
										return _List_fromArray(
											[
												A3(
												$terezka$elm_charts$Internal$Produce$tooltipRow,
												barPresentationConfig.U,
												A2($terezka$elm_charts$Internal$Produce$toDefaultName, identification, barSeriesConfig.eW),
												barSeriesConfig.kv(bin.f6))
											]);
									}
								});
						}));
			});
		var forEachBarSeriesConfig = F6(
			function (bins, absoluteIndex, stackSeriesConfigIndex, numOfBarsInStack, barSeriesConfigIndex, barSeriesConfig) {
				var absoluteIndexNew = absoluteIndex + barSeriesConfigIndex;
				var _v8 = $elm$core$List$unzip(
					A2(
						$elm$core$List$indexedMap,
						A5(forEachDataPoint, absoluteIndexNew, stackSeriesConfigIndex, barSeriesConfigIndex, numOfBarsInStack, barSeriesConfig),
						bins));
				var limits = _v8.a;
				var toBarItems = _v8.b;
				return _Utils_Tuple2(
					limits,
					F2(
						function (topLevel, localPlane) {
							var barItems = A2(
								$elm$core$List$map,
								function (i) {
									return A2(i, topLevel, localPlane);
								},
								toBarItems);
							return A2(
								$terezka$elm_charts$Internal$Helpers$withFirst,
								barItems,
								F2(
									function (first, rest) {
										var groupPosition = A2($terezka$elm_charts$Internal$Coordinates$foldPosition, $terezka$elm_charts$Internal$Item$getPosition, barItems);
										var groupLimits = A2($terezka$elm_charts$Internal$Coordinates$foldPosition, $terezka$elm_charts$Internal$Item$getLimits, barItems);
										return A2(
											$terezka$elm_charts$Internal$Item$Rendered,
											_Utils_Tuple2(first, rest),
											{
												E: groupLimits,
												hm: A3($terezka$elm_charts$Internal$Coordinates$convertPos, topLevel, localPlane, groupLimits),
												hp: localPlane,
												jx: topLevel,
												A: groupPosition,
												jA: A3($terezka$elm_charts$Internal$Coordinates$convertPos, topLevel, localPlane, groupPosition),
												aX: function (_v9) {
													return A2(
														$elm$svg$Svg$g,
														_List_fromArray(
															[
																$elm$svg$Svg$Attributes$class('elm-charts__series')
															]),
														A2($elm$core$List$map, $terezka$elm_charts$Internal$Item$render, barItems));
												},
												ku: function (_v10) {
													return _List_fromArray(
														[
															A2(
															$elm$html$Html$table,
															_List_fromArray(
																[
																	A2($elm$html$Html$Attributes$style, 'margin', '0')
																]),
															A2($elm$core$List$concatMap, $terezka$elm_charts$Internal$Item$tooltip, barItems))
														]);
												}
											});
									}));
						}));
			});
		var forEachStackSeriesConfig = F3(
			function (bins, stackSeriesConfig, _v6) {
				var absoluteIndex = _v6.a;
				var stackSeriesConfigIndex = _v6.b;
				var _v7 = _v6.c;
				var limits = _v7.a;
				var items = _v7.b;
				var _v4 = $elm$core$List$unzip(
					function () {
						if (!stackSeriesConfig.$) {
							var barSeriesConfig = stackSeriesConfig.a;
							return _List_fromArray(
								[
									A6(forEachBarSeriesConfig, bins, absoluteIndex, stackSeriesConfigIndex, 1, 0, barSeriesConfig)
								]);
						} else {
							var barSeriesConfigs = stackSeriesConfig.a;
							var numOfBarsInStack = $elm$core$List$length(barSeriesConfigs);
							return A2(
								$elm$core$List$indexedMap,
								A4(forEachBarSeriesConfig, bins, absoluteIndex, stackSeriesConfigIndex, numOfBarsInStack),
								barSeriesConfigs);
						}
					}());
				var newLimits = _v4.a;
				var seriesItems = _v4.b;
				return _Utils_Tuple3(
					absoluteIndex + $elm$core$List$length(seriesItems),
					stackSeriesConfigIndex + 1,
					_Utils_Tuple2(
						_Utils_ap(
							limits,
							$elm$core$List$concat(newLimits)),
						F2(
							function (topLevel, localPlane) {
								return _Utils_ap(
									A2(items, topLevel, localPlane),
									A2(
										$elm$core$List$filterMap,
										$elm$core$Basics$identity,
										A2(
											$elm$core$List$map,
											function (i) {
												return A2(i, topLevel, localPlane);
											},
											seriesItems)));
							})));
			});
		return function (bins) {
			return function (_v2) {
				var newElementIndex = _v2.a;
				var _v3 = _v2.c;
				var limits = _v3.a;
				var items = _v3.b;
				return _Utils_Tuple3(newElementIndex, limits, items);
			}(
				A3(
					$elm$core$List$foldl,
					forEachStackSeriesConfig(bins),
					_Utils_Tuple3(
						elementIndex,
						0,
						_Utils_Tuple2(
							_List_Nil,
							F2(
								function (_v0, _v1) {
									return _List_Nil;
								}))),
					properties));
		}(
			A2(
				$terezka$elm_charts$Internal$Helpers$withSurround,
				data,
				$terezka$elm_charts$Internal$Produce$toBin(barsConfig)));
	});
var $terezka$elm_charts$Chart$barsMap = F4(
	function (mapData, edits, properties, data) {
		return $terezka$elm_charts$Chart$Indexed(
			F2(
				function (_v0, index) {
					var legends = A3($terezka$elm_charts$Internal$Legend$toBarLegends, index, edits, properties);
					var barsConfig = A2($terezka$elm_charts$Internal$Helpers$apply, edits, $terezka$elm_charts$Internal$Produce$defaultBars);
					var _v1 = A4($terezka$elm_charts$Internal$Produce$toBarSeries, index, edits, properties, data);
					var newElementIndex = _v1.a;
					var limits = _v1.b;
					var items = _v1.c;
					var toItems = F2(
						function (topLevel, localPlane) {
							return A2(
								$elm$core$List$concatMap,
								A2(
									$elm$core$Basics$composeR,
									$terezka$elm_charts$Internal$Many$getMembers,
									$elm$core$List$map(
										$terezka$elm_charts$Internal$Item$map(mapData))),
								A2(items, topLevel, localPlane));
						});
					var toTicks = F2(
						function (plane, acc) {
							return _Utils_update(
								acc,
								{
									R: _Utils_ap(
										acc.R,
										barsConfig.l ? A2(
											$elm$core$List$concatMap,
											function (limit) {
												return _List_fromArray(
													[limit.bm, limit.bS]);
											},
											limits) : _List_Nil)
								});
						});
					return _Utils_Tuple2(
						A5(
							$terezka$elm_charts$Chart$BarsElement,
							A2($terezka$elm_charts$Internal$Coordinates$foldPosition, $elm$core$Basics$identity, limits),
							toItems,
							legends,
							toTicks,
							F2(
								function (topLevel, plane) {
									return A2(
										$elm$svg$Svg$map,
										$elm$core$Basics$never,
										A2(
											$elm$svg$Svg$g,
											_List_fromArray(
												[
													$elm$svg$Svg$Attributes$class('elm-charts__bar-series')
												]),
											A2(
												$elm$core$List$map,
												$terezka$elm_charts$Internal$Item$render,
												A2(items, topLevel, plane))));
								})),
						newElementIndex);
				}));
	});
var $terezka$elm_charts$Chart$bars = F3(
	function (edits, properties, data) {
		return A4($terezka$elm_charts$Chart$barsMap, $elm$core$Basics$identity, edits, properties, data);
	});
var $terezka$elm_charts$Internal$Many$Remodel = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $terezka$elm_charts$Internal$Item$getTopLevelPosition = function (_v0) {
	var item = _v0.b;
	return item.jA;
};
var $terezka$elm_charts$Internal$Item$isBar = function (_v0) {
	var meta = _v0.a;
	var item = _v0.b;
	var _v1 = meta.jG;
	if (_v1.$ === 1) {
		var bar = _v1.a;
		return $elm$core$Maybe$Just(
			A2(
				$terezka$elm_charts$Internal$Item$Rendered,
				{U: meta.U, f6: meta.f6, hb: meta.hb, hi: meta.hi, O: meta.O, jG: bar, ko: $terezka$elm_charts$Internal$Item$Bar, kv: meta.kv, bm: meta.bm, bS: meta.bS, ck: meta.ck},
				item));
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $terezka$elm_charts$Internal$Many$bars = A2(
	$terezka$elm_charts$Internal$Many$Remodel,
	$terezka$elm_charts$Internal$Item$getTopLevelPosition,
	$elm$core$List$filterMap($terezka$elm_charts$Internal$Item$isBar));
var $terezka$elm_charts$Chart$Item$bars = $terezka$elm_charts$Internal$Many$bars;
var $terezka$elm_charts$Internal$Many$andThen = F2(
	function (_v0, _v1) {
		var toPos2 = _v0.a;
		var func2 = _v0.b;
		var toPos1 = _v1.a;
		var func1 = _v1.b;
		return A2(
			$terezka$elm_charts$Internal$Many$Remodel,
			toPos2,
			function (items) {
				return func2(
					func1(items));
			});
	});
var $terezka$elm_charts$Chart$Item$andThen = $terezka$elm_charts$Internal$Many$andThen;
var $terezka$elm_charts$Internal$Many$editLimits = F2(
	function (edit, _v0) {
		var _v1 = _v0.a;
		var x = _v1.a;
		var xs = _v1.b;
		var item = _v0.b;
		return A2(
			$terezka$elm_charts$Internal$Item$Rendered,
			_Utils_Tuple2(x, xs),
			_Utils_update(
				item,
				{
					E: A2(edit, x, item.E)
				}));
	});
var $terezka$elm_charts$Internal$Item$getX1 = function (_v0) {
	var meta = _v0.a;
	return meta.bm;
};
var $terezka$elm_charts$Internal$Item$getX2 = function (_v0) {
	var meta = _v0.a;
	return meta.bS;
};
var $elm$core$List$partition = F2(
	function (pred, list) {
		var step = F2(
			function (x, _v0) {
				var trues = _v0.a;
				var falses = _v0.b;
				return pred(x) ? _Utils_Tuple2(
					A2($elm$core$List$cons, x, trues),
					falses) : _Utils_Tuple2(
					trues,
					A2($elm$core$List$cons, x, falses));
			});
		return A3(
			$elm$core$List$foldr,
			step,
			_Utils_Tuple2(_List_Nil, _List_Nil),
			list);
	});
var $terezka$elm_charts$Internal$Helpers$gatherWith = F2(
	function (testFn, list) {
		var helper = F2(
			function (scattered, gathered) {
				if (!scattered.b) {
					return $elm$core$List$reverse(gathered);
				} else {
					var toGather = scattered.a;
					var population = scattered.b;
					var _v1 = A2(
						$elm$core$List$partition,
						testFn(toGather),
						population);
					var gathering = _v1.a;
					var remaining = _v1.b;
					return A2(
						helper,
						remaining,
						A2(
							$elm$core$List$cons,
							_Utils_Tuple2(toGather, gathering),
							gathered));
				}
			});
		return A2(helper, list, _List_Nil);
	});
var $terezka$elm_charts$Internal$Item$getTopLevelLimits = function (_v0) {
	var item = _v0.b;
	return item.hm;
};
var $terezka$elm_charts$Internal$Item$getTopLevelPlane = function (_v0) {
	var item = _v0.b;
	return item.jx;
};
var $terezka$elm_charts$Internal$Many$toGroup = F2(
	function (first, rest) {
		var plane = $terezka$elm_charts$Internal$Item$getTopLevelPlane(first);
		var all = A2($elm$core$List$cons, first, rest);
		var limits = A2($terezka$elm_charts$Internal$Coordinates$foldPosition, $terezka$elm_charts$Internal$Item$getTopLevelLimits, all);
		var position = A2($terezka$elm_charts$Internal$Coordinates$foldPosition, $terezka$elm_charts$Internal$Item$getTopLevelPosition, all);
		return A2(
			$terezka$elm_charts$Internal$Item$Rendered,
			_Utils_Tuple2(first, rest),
			{
				E: limits,
				hm: limits,
				hp: plane,
				jx: plane,
				A: position,
				jA: position,
				aX: function (_v0) {
					return A2(
						$elm$svg$Svg$g,
						_List_fromArray(
							[
								$elm$svg$Svg$Attributes$class('elm-charts__group')
							]),
						A2($elm$core$List$map, $terezka$elm_charts$Internal$Item$render, all));
				},
				ku: function (c) {
					return _List_fromArray(
						[
							A2(
							$elm$html$Html$table,
							_List_Nil,
							A2($elm$core$List$concatMap, $terezka$elm_charts$Internal$Item$tooltip, all))
						]);
				}
			});
	});
var $terezka$elm_charts$Internal$Many$groupingHelp = F2(
	function (_v0, items) {
		var shared = _v0.ce;
		var equality = _v0.b1;
		var edits = _v0.b$;
		var toShared = function (_v2) {
			var meta = _v2.a;
			var item = _v2.b;
			return shared(meta);
		};
		var toNewGroup = function (_v1) {
			var i = _v1.a;
			var is = _v1.b;
			return edits(
				A2($terezka$elm_charts$Internal$Many$toGroup, i, is));
		};
		var toEquality = F2(
			function (aO, bO) {
				return A2(
					equality,
					toShared(aO),
					toShared(bO));
			});
		return A2(
			$elm$core$List$map,
			toNewGroup,
			A2($terezka$elm_charts$Internal$Helpers$gatherWith, toEquality, items));
	});
var $terezka$elm_charts$Internal$Many$bins = A2(
	$terezka$elm_charts$Internal$Many$Remodel,
	$terezka$elm_charts$Internal$Item$getPosition,
	$terezka$elm_charts$Internal$Many$groupingHelp(
		{
			b$: $terezka$elm_charts$Internal$Many$editLimits(
				F2(
					function (item, pos) {
						return _Utils_update(
							pos,
							{
								bm: $terezka$elm_charts$Internal$Item$getX1(item),
								bS: $terezka$elm_charts$Internal$Item$getX2(item)
							});
					})),
			b1: F2(
				function (a, b) {
					return _Utils_eq(a.bm, b.bm) && (_Utils_eq(a.bS, b.bS) && (_Utils_eq(a.cq, b.cq) && _Utils_eq(a.dN, b.dN)));
				}),
			ce: function (config) {
				return {dN: config.hb.dN, cq: config.hb.ge, bm: config.bm, bS: config.bS};
			}
		}));
var $terezka$elm_charts$Chart$Item$bins = $terezka$elm_charts$Internal$Many$bins;
var $terezka$elm_charts$Internal$Svg$defaultLabel = {o: $elm$core$Maybe$Nothing, g: _List_Nil, K: 'white', T: 0, U: '#808BAB', q: $elm$core$Maybe$Nothing, r: $elm$core$Maybe$Nothing, s: false, w: 0, y: false, m: 0, n: 0};
var $terezka$elm_charts$Internal$Coordinates$bottom = function (pos) {
	return {e4: pos.bm + ((pos.bS - pos.bm) / 2), ck: pos.kQ};
};
var $terezka$elm_charts$Internal$Item$getPositionIn = F2(
	function (plane, _v0) {
		var item = _v0.b;
		return A3($terezka$elm_charts$Internal$Coordinates$convertPos, plane, item.hp, item.A);
	});
var $terezka$elm_charts$Chart$Item$getBottom = function (p) {
	return A2(
		$elm$core$Basics$composeR,
		$terezka$elm_charts$Internal$Item$getPositionIn(p),
		$terezka$elm_charts$Internal$Coordinates$bottom);
};
var $terezka$elm_charts$Chart$defaultLabel = {o: $terezka$elm_charts$Internal$Svg$defaultLabel.o, g: $terezka$elm_charts$Internal$Svg$defaultLabel.g, K: $terezka$elm_charts$Internal$Svg$defaultLabel.K, T: $terezka$elm_charts$Internal$Svg$defaultLabel.T, U: $terezka$elm_charts$Internal$Svg$defaultLabel.U, q: $terezka$elm_charts$Internal$Svg$defaultLabel.q, r: $terezka$elm_charts$Internal$Svg$defaultLabel.r, M: $elm$core$Maybe$Nothing, s: $terezka$elm_charts$Internal$Svg$defaultLabel.s, A: $terezka$elm_charts$Chart$Item$getBottom, w: $terezka$elm_charts$Internal$Svg$defaultLabel.w, y: $terezka$elm_charts$Internal$Svg$defaultLabel.y, m: $terezka$elm_charts$Internal$Svg$defaultLabel.m, n: $terezka$elm_charts$Internal$Svg$defaultLabel.n};
var $terezka$elm_charts$Chart$SubElements = function (a) {
	return {$: 10, a: a};
};
var $terezka$elm_charts$Internal$Many$apply = F2(
	function (_v0, items) {
		var func = _v0.b;
		return func(items);
	});
var $terezka$elm_charts$Chart$Item$apply = $terezka$elm_charts$Internal$Many$apply;
var $terezka$elm_charts$Chart$eachCustom = F2(
	function (grouping, func) {
		return $terezka$elm_charts$Chart$SubElements(
			F2(
				function (p, items) {
					var processed = A2($terezka$elm_charts$Chart$Item$apply, grouping, items);
					return A2(
						$elm$core$List$concatMap,
						func(p),
						processed);
				}));
	});
var $terezka$elm_charts$Internal$Item$getDatum = function (_v0) {
	var meta = _v0.a;
	return meta.f6;
};
var $terezka$elm_charts$Internal$Many$getData = function (_v0) {
	var _v1 = _v0.a;
	var x = _v1.a;
	var xs = _v1.b;
	return $terezka$elm_charts$Internal$Item$getDatum(x);
};
var $terezka$elm_charts$Chart$Item$getOneData = $terezka$elm_charts$Internal$Many$getData;
var $elm$svg$Svg$foreignObject = $elm$svg$Svg$trustedNode('foreignObject');
var $elm$svg$Svg$Attributes$transform = _VirtualDom_attribute('transform');
var $terezka$elm_charts$Internal$Svg$position = F6(
	function (plane, rotation, x_, y_, xOff_, yOff_) {
		return $elm$svg$Svg$Attributes$transform(
			'translate(' + ($elm$core$String$fromFloat(
				A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x_) + xOff_) + (',' + ($elm$core$String$fromFloat(
				A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y_) + yOff_) + (') rotate(' + ($elm$core$String$fromFloat(rotation) + ')'))))));
	});
var $elm$svg$Svg$Attributes$style = _VirtualDom_attribute('style');
var $elm$svg$Svg$text_ = $elm$svg$Svg$trustedNode('text');
var $elm$svg$Svg$tspan = $elm$svg$Svg$trustedNode('tspan');
var $terezka$elm_charts$Internal$Svg$label = F4(
	function (plane, config, inner, point) {
		var _v0 = config.q;
		if (_v0.$ === 1) {
			var withOverflowWrap = function (el) {
				return config.s ? A2(
					$elm$svg$Svg$g,
					_List_fromArray(
						[
							$terezka$elm_charts$Internal$Svg$withinChartArea(plane)
						]),
					_List_fromArray(
						[el])) : el;
			};
			var uppercaseStyle = config.y ? 'text-transform: uppercase;' : '';
			var fontStyle = function () {
				var _v5 = config.r;
				if (!_v5.$) {
					var size_ = _v5.a;
					return 'font-size: ' + ($elm$core$String$fromInt(size_) + 'px;');
				} else {
					return '';
				}
			}();
			var anchorStyle = function () {
				var _v1 = config.o;
				if (_v1.$ === 1) {
					return 'text-anchor: middle;';
				} else {
					switch (_v1.a) {
						case 0:
							var _v2 = _v1.a;
							return 'text-anchor: end;';
						case 1:
							var _v3 = _v1.a;
							return 'text-anchor: start;';
						default:
							var _v4 = _v1.a;
							return 'text-anchor: middle;';
					}
				}
			}();
			return withOverflowWrap(
				A4(
					$terezka$elm_charts$Internal$Svg$withAttrs,
					config.g,
					$elm$svg$Svg$text_,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$class('elm-charts__label'),
							$elm$svg$Svg$Attributes$stroke(config.K),
							$elm$svg$Svg$Attributes$strokeWidth(
							$elm$core$String$fromFloat(config.T)),
							$elm$svg$Svg$Attributes$fill(config.U),
							A6($terezka$elm_charts$Internal$Svg$position, plane, -config.w, point.e4, point.ck, config.m, config.n),
							$elm$svg$Svg$Attributes$style(
							A2(
								$elm$core$String$join,
								' ',
								_List_fromArray(
									['pointer-events: none;', fontStyle, anchorStyle, uppercaseStyle])))
						]),
					_List_fromArray(
						[
							A2($elm$svg$Svg$tspan, _List_Nil, inner)
						])));
		} else {
			var ellipsis = _v0.a;
			var xOffWithAnchor = function () {
				var _v11 = config.o;
				if (_v11.$ === 1) {
					return config.m - (ellipsis.kM / 2);
				} else {
					switch (_v11.a) {
						case 0:
							var _v12 = _v11.a;
							return config.m - ellipsis.kM;
						case 1:
							var _v13 = _v11.a;
							return config.m;
						default:
							var _v14 = _v11.a;
							return config.m - (ellipsis.kM / 2);
					}
				}
			}();
			var withOverflowWrap = function (el) {
				return config.s ? A2(
					$elm$svg$Svg$g,
					_List_fromArray(
						[
							$terezka$elm_charts$Internal$Svg$withinChartArea(plane)
						]),
					_List_fromArray(
						[el])) : el;
			};
			var uppercaseStyle = config.y ? A2($elm$html$Html$Attributes$style, 'text-transform', 'uppercase') : A2($elm$html$Html$Attributes$style, '', '');
			var fontStyle = function () {
				var _v10 = config.r;
				if (!_v10.$) {
					var size_ = _v10.a;
					return A2(
						$elm$html$Html$Attributes$style,
						'font-size',
						$elm$core$String$fromInt(size_) + 'px');
				} else {
					return A2($elm$html$Html$Attributes$style, '', '');
				}
			}();
			var anchorStyle = function () {
				var _v6 = config.o;
				if (_v6.$ === 1) {
					return A2($elm$html$Html$Attributes$style, 'text-align', 'center');
				} else {
					switch (_v6.a) {
						case 0:
							var _v7 = _v6.a;
							return A2($elm$html$Html$Attributes$style, 'text-align', 'right');
						case 1:
							var _v8 = _v6.a;
							return A2($elm$html$Html$Attributes$style, 'text-align', 'left');
						default:
							var _v9 = _v6.a;
							return A2($elm$html$Html$Attributes$style, 'text-align', 'center');
					}
				}
			}();
			return withOverflowWrap(
				A4(
					$terezka$elm_charts$Internal$Svg$withAttrs,
					config.g,
					$elm$svg$Svg$foreignObject,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$class('elm-charts__label'),
							$elm$svg$Svg$Attributes$class('elm-charts__html-label'),
							$elm$svg$Svg$Attributes$width(
							$elm$core$String$fromFloat(ellipsis.kM)),
							$elm$svg$Svg$Attributes$height(
							$elm$core$String$fromFloat(ellipsis.d1)),
							A6($terezka$elm_charts$Internal$Svg$position, plane, -config.w, point.e4, point.ck, xOffWithAnchor, config.n - 10)
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									A2($elm$html$Html$Attributes$attribute, 'xmlns', 'http://www.w3.org/1999/xhtml'),
									A2($elm$html$Html$Attributes$style, 'white-space', 'nowrap'),
									A2($elm$html$Html$Attributes$style, 'overflow', 'hidden'),
									A2($elm$html$Html$Attributes$style, 'text-overflow', 'ellipsis'),
									A2($elm$html$Html$Attributes$style, 'height', '100%'),
									A2($elm$html$Html$Attributes$style, 'pointer-events', 'none'),
									A2($elm$html$Html$Attributes$style, 'color', config.U),
									fontStyle,
									uppercaseStyle,
									anchorStyle
								]),
							inner)
						])));
		}
	});
var $terezka$elm_charts$Chart$SvgElement = function (a) {
	return {$: 13, a: a};
};
var $terezka$elm_charts$Chart$svg = function (func) {
	return $terezka$elm_charts$Chart$SvgElement(
		function (p) {
			return func(p);
		});
};
var $elm$svg$Svg$text = $elm$virtual_dom$VirtualDom$text;
var $terezka$elm_charts$Chart$toLabelFromItemLabel = function (config) {
	return {o: config.o, g: config.g, K: config.K, T: config.T, U: config.U, q: config.q, r: config.r, s: config.s, w: config.w, y: config.y, m: config.m, n: config.n};
};
var $terezka$elm_charts$Chart$binLabels = F2(
	function (toLabel, edits) {
		return A2(
			$terezka$elm_charts$Chart$eachCustom,
			A2($terezka$elm_charts$Chart$Item$andThen, $terezka$elm_charts$Chart$Item$bins, $terezka$elm_charts$Chart$Item$bars),
			F2(
				function (p, item) {
					var config = A2($terezka$elm_charts$Internal$Helpers$apply, edits, $terezka$elm_charts$Chart$defaultLabel);
					var text = function () {
						var _v1 = config.M;
						if (!_v1.$) {
							var formatting = _v1.a;
							return formatting(item);
						} else {
							return toLabel(
								$terezka$elm_charts$Chart$Item$getOneData(item));
						}
					}();
					return _List_fromArray(
						[
							$terezka$elm_charts$Chart$svg(
							function (_v0) {
								return A4(
									$terezka$elm_charts$Internal$Svg$label,
									p,
									$terezka$elm_charts$Chart$toLabelFromItemLabel(config),
									_List_fromArray(
										[
											$elm$svg$Svg$text(text)
										]),
									A2(config.A, p, item));
							})
						]);
				}));
	});
var $terezka$elm_charts$Internal$Svg$Event = F2(
	function (name, handler) {
		return {d$: handler, O: name};
	});
var $terezka$elm_charts$Chart$GridElement = function (a) {
	return {$: 9, a: a};
};
var $terezka$elm_charts$Internal$Svg$Circle = 0;
var $terezka$elm_charts$Chart$Attributes$circle = function (config) {
	return _Utils_update(
		config,
		{
			bf: $elm$core$Maybe$Just(0)
		});
};
var $terezka$elm_charts$Internal$Helpers$darkGray = 'rgb(200 200 200)';
var $terezka$elm_charts$Chart$Attributes$dashed = function (value) {
	return function (config) {
		return _Utils_update(
			config,
			{bZ: value});
	};
};
var $terezka$elm_charts$Internal$Svg$defaultDot = {K: '', fl: 1, T: 0, U: $terezka$elm_charts$Internal$Helpers$pink, s: false, g6: 0, g7: '', g8: 5, ao: 1, bf: $elm$core$Maybe$Nothing, eL: 6};
var $terezka$elm_charts$Internal$Svg$isWithinPlane = F3(
	function (plane, x, y) {
		return _Utils_eq(
			A3($elm$core$Basics$clamp, plane.e4.ac, plane.e4.ef, x),
			x) && _Utils_eq(
			A3($elm$core$Basics$clamp, plane.ck.ac, plane.ck.ef, y),
			y);
	});
var $elm$core$Basics$pi = _Basics_pi;
var $elm$core$Basics$sqrt = _Basics_sqrt;
var $terezka$elm_charts$Internal$Svg$plusPath = F4(
	function (area_, off, x_, y_) {
		var side = $elm$core$Basics$sqrt(area_ / 4) + off;
		var r6 = side / 2;
		var r3 = side;
		return A2(
			$elm$core$String$join,
			' ',
			_List_fromArray(
				[
					'M' + ($elm$core$String$fromFloat(x_ - r6) + (' ' + $elm$core$String$fromFloat(((y_ - r3) - r6) + off))),
					'v' + $elm$core$String$fromFloat(r3 - off),
					'h' + $elm$core$String$fromFloat((-r3) + off),
					'v' + $elm$core$String$fromFloat(r3),
					'h' + $elm$core$String$fromFloat(r3 - off),
					'v' + $elm$core$String$fromFloat(r3 - off),
					'h' + $elm$core$String$fromFloat(r3),
					'v' + $elm$core$String$fromFloat((-r3) + off),
					'h' + $elm$core$String$fromFloat(r3 - off),
					'v' + $elm$core$String$fromFloat(-r3),
					'h' + $elm$core$String$fromFloat((-r3) + off),
					'v' + $elm$core$String$fromFloat((-r3) + off),
					'h' + $elm$core$String$fromFloat(-r3),
					'v' + $elm$core$String$fromFloat(r3 - off)
				]));
	});
var $elm$svg$Svg$rect = $elm$svg$Svg$trustedNode('rect');
var $elm$core$Basics$degrees = function (angleInDegrees) {
	return (angleInDegrees * $elm$core$Basics$pi) / 180;
};
var $elm$core$Basics$tan = _Basics_tan;
var $terezka$elm_charts$Internal$Svg$trianglePath = F4(
	function (area_, off, x_, y_) {
		var side = $elm$core$Basics$sqrt(
			(area_ * 4) / $elm$core$Basics$sqrt(3)) + (off * $elm$core$Basics$sqrt(3));
		var height = ($elm$core$Basics$sqrt(3) * side) / 2;
		var fromMiddle = height - (($elm$core$Basics$tan(
			$elm$core$Basics$degrees(30)) * side) / 2);
		return A2(
			$elm$core$String$join,
			' ',
			_List_fromArray(
				[
					'M' + ($elm$core$String$fromFloat(x_) + (' ' + $elm$core$String$fromFloat(y_ - fromMiddle))),
					'l' + ($elm$core$String$fromFloat((-side) / 2) + (' ' + $elm$core$String$fromFloat(height))),
					'h' + $elm$core$String$fromFloat(side),
					'z'
				]));
	});
var $elm$svg$Svg$Attributes$x = _VirtualDom_attribute('x');
var $terezka$elm_charts$Internal$Svg$dot = F5(
	function (plane, toX, toY, config, datum_) {
		var yOrg = toY(datum_);
		var y_ = A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, yOrg);
		var xOrg = toX(datum_);
		var x_ = A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, xOrg);
		var styleAttrs = _List_fromArray(
			[
				$elm$svg$Svg$Attributes$stroke(
				(config.K === '') ? config.U : config.K),
				$elm$svg$Svg$Attributes$strokeWidth(
				$elm$core$String$fromFloat(config.T)),
				$elm$svg$Svg$Attributes$strokeOpacity(
				$elm$core$String$fromFloat(config.fl)),
				$elm$svg$Svg$Attributes$fillOpacity(
				$elm$core$String$fromFloat(config.ao)),
				$elm$svg$Svg$Attributes$fill(config.U),
				$elm$svg$Svg$Attributes$class('elm-charts__dot'),
				config.s ? $terezka$elm_charts$Internal$Svg$withinChartArea(plane) : $elm$svg$Svg$Attributes$class('')
			]);
		var showDot = A3($terezka$elm_charts$Internal$Svg$isWithinPlane, plane, xOrg, yOrg) || config.s;
		var highlightColor = (config.g7 === '') ? config.U : config.g7;
		var highlightAttrs = _List_fromArray(
			[
				$elm$svg$Svg$Attributes$stroke(highlightColor),
				$elm$svg$Svg$Attributes$strokeWidth(
				$elm$core$String$fromFloat(config.g8)),
				$elm$svg$Svg$Attributes$strokeOpacity(
				$elm$core$String$fromFloat(config.g6)),
				$elm$svg$Svg$Attributes$fill('transparent'),
				$elm$svg$Svg$Attributes$class('elm-charts__dot-highlight')
			]);
		var view = F3(
			function (toEl, highlightOff, toAttrs) {
				return (config.g6 > 0) ? A2(
					$elm$svg$Svg$g,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$class('elm-charts__dot-container')
						]),
					_List_fromArray(
						[
							A2(
							toEl,
							_Utils_ap(
								toAttrs(highlightOff),
								highlightAttrs),
							_List_Nil),
							A2(
							toEl,
							_Utils_ap(
								toAttrs(0),
								styleAttrs),
							_List_Nil)
						])) : A2(
					toEl,
					_Utils_ap(
						toAttrs(0),
						styleAttrs),
					_List_Nil);
			});
		var area_ = (2 * $elm$core$Basics$pi) * config.eL;
		if (!showDot) {
			return $elm$svg$Svg$text('');
		} else {
			var _v0 = config.bf;
			if (_v0.$ === 1) {
				return $elm$svg$Svg$text('');
			} else {
				switch (_v0.a) {
					case 0:
						var _v1 = _v0.a;
						return A3(
							view,
							$elm$svg$Svg$circle,
							config.g8 / 2,
							function (off) {
								var radius = $elm$core$Basics$sqrt(area_ / $elm$core$Basics$pi);
								return _List_fromArray(
									[
										$elm$svg$Svg$Attributes$cx(
										$elm$core$String$fromFloat(x_)),
										$elm$svg$Svg$Attributes$cy(
										$elm$core$String$fromFloat(y_)),
										$elm$svg$Svg$Attributes$r(
										$elm$core$String$fromFloat(radius + off))
									]);
							});
					case 1:
						var _v2 = _v0.a;
						return A3(
							view,
							$elm$svg$Svg$path,
							config.g8,
							function (off) {
								return _List_fromArray(
									[
										$elm$svg$Svg$Attributes$d(
										A4($terezka$elm_charts$Internal$Svg$trianglePath, area_, off, x_, y_))
									]);
							});
					case 2:
						var _v3 = _v0.a;
						return A3(
							view,
							$elm$svg$Svg$rect,
							config.g8,
							function (off) {
								var side = $elm$core$Basics$sqrt(area_);
								var sideOff = side + off;
								return _List_fromArray(
									[
										$elm$svg$Svg$Attributes$x(
										$elm$core$String$fromFloat(x_ - (sideOff / 2))),
										$elm$svg$Svg$Attributes$y(
										$elm$core$String$fromFloat(y_ - (sideOff / 2))),
										$elm$svg$Svg$Attributes$width(
										$elm$core$String$fromFloat(sideOff)),
										$elm$svg$Svg$Attributes$height(
										$elm$core$String$fromFloat(sideOff))
									]);
							});
					case 3:
						var _v4 = _v0.a;
						return A3(
							view,
							$elm$svg$Svg$rect,
							config.g8,
							function (off) {
								var side = $elm$core$Basics$sqrt(area_);
								var sideOff = side + off;
								return _List_fromArray(
									[
										$elm$svg$Svg$Attributes$x(
										$elm$core$String$fromFloat(x_ - (sideOff / 2))),
										$elm$svg$Svg$Attributes$y(
										$elm$core$String$fromFloat(y_ - (sideOff / 2))),
										$elm$svg$Svg$Attributes$width(
										$elm$core$String$fromFloat(sideOff)),
										$elm$svg$Svg$Attributes$height(
										$elm$core$String$fromFloat(sideOff)),
										$elm$svg$Svg$Attributes$transform(
										'rotate(45 ' + ($elm$core$String$fromFloat(x_) + (' ' + ($elm$core$String$fromFloat(y_) + ')'))))
									]);
							});
					case 4:
						var _v5 = _v0.a;
						return A3(
							view,
							$elm$svg$Svg$path,
							config.g8,
							function (off) {
								return _List_fromArray(
									[
										$elm$svg$Svg$Attributes$d(
										A4($terezka$elm_charts$Internal$Svg$plusPath, area_, off, x_, y_)),
										$elm$svg$Svg$Attributes$transform(
										'rotate(45 ' + ($elm$core$String$fromFloat(x_) + (' ' + ($elm$core$String$fromFloat(y_) + ')'))))
									]);
							});
					default:
						var _v6 = _v0.a;
						return A3(
							view,
							$elm$svg$Svg$path,
							config.g8,
							function (off) {
								return _List_fromArray(
									[
										$elm$svg$Svg$Attributes$d(
										A4($terezka$elm_charts$Internal$Svg$plusPath, area_, off, x_, y_))
									]);
							});
				}
			}
		}
	});
var $terezka$elm_charts$Chart$Svg$dot = F4(
	function (plane, toX, toY, edits) {
		return A4(
			$terezka$elm_charts$Internal$Svg$dot,
			plane,
			toX,
			toY,
			A2($terezka$elm_charts$Internal$Helpers$apply, edits, $terezka$elm_charts$Internal$Svg$defaultDot));
	});
var $terezka$elm_charts$Internal$Helpers$gray = '#EFF2FA';
var $terezka$elm_charts$Internal$Svg$defaultLine = {g: _List_Nil, fm: false, U: 'rgb(210, 210, 210)', bZ: _List_Nil, f: false, s: false, ao: 1, kj: -90, kk: 0, kM: 1, bm: $elm$core$Maybe$Nothing, bS: $elm$core$Maybe$Nothing, kP: $elm$core$Maybe$Nothing, m: 0, kQ: $elm$core$Maybe$Nothing, dl: $elm$core$Maybe$Nothing, kR: $elm$core$Maybe$Nothing, n: 0};
var $elm$core$Basics$cos = _Basics_cos;
var $terezka$elm_charts$Internal$Svg$lengthInCartesianX = $terezka$elm_charts$Internal$Coordinates$scaleCartesianX;
var $terezka$elm_charts$Internal$Svg$lengthInCartesianY = $terezka$elm_charts$Internal$Coordinates$scaleCartesianY;
var $elm$core$Basics$sin = _Basics_sin;
var $elm$svg$Svg$Attributes$strokeDasharray = _VirtualDom_attribute('stroke-dasharray');
var $terezka$elm_charts$Internal$Svg$line = F2(
	function (plane, config) {
		var angle = $elm$core$Basics$degrees(config.kj);
		var _v0 = function () {
			var _v3 = _Utils_Tuple3(
				_Utils_Tuple2(config.bm, config.bS),
				_Utils_Tuple2(config.kQ, config.dl),
				_Utils_Tuple2(config.kP, config.kR));
			if (!_v3.a.a.$) {
				if (!_v3.a.b.$) {
					if (_v3.b.a.$ === 1) {
						if (_v3.b.b.$ === 1) {
							var _v4 = _v3.a;
							var a = _v4.a.a;
							var b = _v4.b.a;
							var _v5 = _v3.b;
							var _v6 = _v5.a;
							var _v7 = _v5.b;
							return _Utils_Tuple2(
								_Utils_Tuple2(a, b),
								_Utils_Tuple2(plane.ck.ac, plane.ck.ac));
						} else {
							var _v38 = _v3.a;
							var a = _v38.a.a;
							var b = _v38.b.a;
							var _v39 = _v3.b;
							var _v40 = _v39.a;
							var c = _v39.b.a;
							return _Utils_Tuple2(
								_Utils_Tuple2(a, b),
								_Utils_Tuple2(c, c));
						}
					} else {
						if (_v3.b.b.$ === 1) {
							var _v41 = _v3.a;
							var a = _v41.a.a;
							var b = _v41.b.a;
							var _v42 = _v3.b;
							var c = _v42.a.a;
							var _v43 = _v42.b;
							return _Utils_Tuple2(
								_Utils_Tuple2(a, b),
								_Utils_Tuple2(c, c));
						} else {
							return _Utils_Tuple2(
								_Utils_Tuple2(
									A2($elm$core$Maybe$withDefault, plane.e4.ac, config.bm),
									A2($elm$core$Maybe$withDefault, plane.e4.ef, config.bS)),
								_Utils_Tuple2(
									A2($elm$core$Maybe$withDefault, plane.ck.ac, config.kQ),
									A2($elm$core$Maybe$withDefault, plane.ck.ef, config.dl)));
						}
					}
				} else {
					if (_v3.b.a.$ === 1) {
						if (_v3.b.b.$ === 1) {
							var _v8 = _v3.a;
							var a = _v8.a.a;
							var _v9 = _v8.b;
							var _v10 = _v3.b;
							var _v11 = _v10.a;
							var _v12 = _v10.b;
							return _Utils_Tuple2(
								_Utils_Tuple2(a, a),
								_Utils_Tuple2(plane.ck.ac, plane.ck.ef));
						} else {
							if (!_v3.c.a.$) {
								if (!_v3.c.b.$) {
									var _v51 = _v3.a;
									var a = _v51.a.a;
									var _v52 = _v51.b;
									var _v53 = _v3.b;
									var _v54 = _v53.a;
									var b = _v53.b.a;
									var _v55 = _v3.c;
									var xOff = _v55.a.a;
									var yOff = _v55.b.a;
									return _Utils_Tuple2(
										_Utils_Tuple2(
											a,
											a + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, xOff)),
										_Utils_Tuple2(
											b,
											b + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, yOff)));
								} else {
									var _v56 = _v3.a;
									var a = _v56.a.a;
									var _v57 = _v56.b;
									var _v58 = _v3.b;
									var _v59 = _v58.a;
									var b = _v58.b.a;
									var _v60 = _v3.c;
									var xOff = _v60.a.a;
									var _v61 = _v60.b;
									return _Utils_Tuple2(
										_Utils_Tuple2(
											a,
											a + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, xOff)),
										_Utils_Tuple2(b, b));
								}
							} else {
								if (_v3.c.b.$ === 1) {
									var _v44 = _v3.a;
									var a = _v44.a.a;
									var _v45 = _v44.b;
									var _v46 = _v3.b;
									var _v47 = _v46.a;
									var b = _v46.b.a;
									var _v48 = _v3.c;
									var _v49 = _v48.a;
									var _v50 = _v48.b;
									return _Utils_Tuple2(
										_Utils_Tuple2(a, plane.e4.ef),
										_Utils_Tuple2(b, b));
								} else {
									var _v62 = _v3.a;
									var a = _v62.a.a;
									var _v63 = _v62.b;
									var _v64 = _v3.b;
									var _v65 = _v64.a;
									var b = _v64.b.a;
									var _v66 = _v3.c;
									var _v67 = _v66.a;
									var yOff = _v66.b.a;
									return _Utils_Tuple2(
										_Utils_Tuple2(a, a),
										_Utils_Tuple2(
											b,
											b + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, yOff)));
								}
							}
						}
					} else {
						if (!_v3.b.b.$) {
							var _v35 = _v3.a;
							var c = _v35.a.a;
							var _v36 = _v35.b;
							var _v37 = _v3.b;
							var a = _v37.a.a;
							var b = _v37.b.a;
							return _Utils_Tuple2(
								_Utils_Tuple2(c, c),
								_Utils_Tuple2(a, b));
						} else {
							if (!_v3.c.a.$) {
								if (!_v3.c.b.$) {
									var _v75 = _v3.a;
									var a = _v75.a.a;
									var _v76 = _v75.b;
									var _v77 = _v3.b;
									var b = _v77.a.a;
									var _v78 = _v77.b;
									var _v79 = _v3.c;
									var xOff = _v79.a.a;
									var yOff = _v79.b.a;
									return _Utils_Tuple2(
										_Utils_Tuple2(
											a,
											a + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, xOff)),
										_Utils_Tuple2(
											b,
											b + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, yOff)));
								} else {
									var _v80 = _v3.a;
									var a = _v80.a.a;
									var _v81 = _v80.b;
									var _v82 = _v3.b;
									var b = _v82.a.a;
									var _v83 = _v82.b;
									var _v84 = _v3.c;
									var xOff = _v84.a.a;
									var _v85 = _v84.b;
									return _Utils_Tuple2(
										_Utils_Tuple2(
											a,
											a + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, xOff)),
										_Utils_Tuple2(b, b));
								}
							} else {
								if (_v3.c.b.$ === 1) {
									var _v68 = _v3.a;
									var a = _v68.a.a;
									var _v69 = _v68.b;
									var _v70 = _v3.b;
									var b = _v70.a.a;
									var _v71 = _v70.b;
									var _v72 = _v3.c;
									var _v73 = _v72.a;
									var _v74 = _v72.b;
									return _Utils_Tuple2(
										_Utils_Tuple2(a, plane.e4.ef),
										_Utils_Tuple2(b, b));
								} else {
									var _v86 = _v3.a;
									var a = _v86.a.a;
									var _v87 = _v86.b;
									var _v88 = _v3.b;
									var b = _v88.a.a;
									var _v89 = _v88.b;
									var _v90 = _v3.c;
									var _v91 = _v90.a;
									var yOff = _v90.b.a;
									return _Utils_Tuple2(
										_Utils_Tuple2(a, a),
										_Utils_Tuple2(
											b,
											b + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, yOff)));
								}
							}
						}
					}
				}
			} else {
				if (!_v3.a.b.$) {
					if (_v3.b.a.$ === 1) {
						if (_v3.b.b.$ === 1) {
							var _v13 = _v3.a;
							var _v14 = _v13.a;
							var b = _v13.b.a;
							var _v15 = _v3.b;
							var _v16 = _v15.a;
							var _v17 = _v15.b;
							return _Utils_Tuple2(
								_Utils_Tuple2(b, b),
								_Utils_Tuple2(plane.ck.ac, plane.ck.ef));
						} else {
							if (!_v3.c.a.$) {
								if (!_v3.c.b.$) {
									var _v99 = _v3.a;
									var _v100 = _v99.a;
									var a = _v99.b.a;
									var _v101 = _v3.b;
									var _v102 = _v101.a;
									var b = _v101.b.a;
									var _v103 = _v3.c;
									var xOff = _v103.a.a;
									var yOff = _v103.b.a;
									return _Utils_Tuple2(
										_Utils_Tuple2(
											a,
											a + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, xOff)),
										_Utils_Tuple2(
											b,
											b + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, yOff)));
								} else {
									var _v104 = _v3.a;
									var _v105 = _v104.a;
									var a = _v104.b.a;
									var _v106 = _v3.b;
									var _v107 = _v106.a;
									var b = _v106.b.a;
									var _v108 = _v3.c;
									var xOff = _v108.a.a;
									var _v109 = _v108.b;
									return _Utils_Tuple2(
										_Utils_Tuple2(
											a,
											a + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, xOff)),
										_Utils_Tuple2(b, b));
								}
							} else {
								if (_v3.c.b.$ === 1) {
									var _v92 = _v3.a;
									var _v93 = _v92.a;
									var a = _v92.b.a;
									var _v94 = _v3.b;
									var _v95 = _v94.a;
									var b = _v94.b.a;
									var _v96 = _v3.c;
									var _v97 = _v96.a;
									var _v98 = _v96.b;
									return _Utils_Tuple2(
										_Utils_Tuple2(a, plane.e4.ef),
										_Utils_Tuple2(b, b));
								} else {
									var _v110 = _v3.a;
									var _v111 = _v110.a;
									var a = _v110.b.a;
									var _v112 = _v3.b;
									var _v113 = _v112.a;
									var b = _v112.b.a;
									var _v114 = _v3.c;
									var _v115 = _v114.a;
									var yOff = _v114.b.a;
									return _Utils_Tuple2(
										_Utils_Tuple2(a, a),
										_Utils_Tuple2(
											b,
											b + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, yOff)));
								}
							}
						}
					} else {
						if (!_v3.b.b.$) {
							var _v32 = _v3.a;
							var _v33 = _v32.a;
							var c = _v32.b.a;
							var _v34 = _v3.b;
							var a = _v34.a.a;
							var b = _v34.b.a;
							return _Utils_Tuple2(
								_Utils_Tuple2(c, c),
								_Utils_Tuple2(a, b));
						} else {
							if (!_v3.c.a.$) {
								if (!_v3.c.b.$) {
									var _v123 = _v3.a;
									var _v124 = _v123.a;
									var a = _v123.b.a;
									var _v125 = _v3.b;
									var b = _v125.a.a;
									var _v126 = _v125.b;
									var _v127 = _v3.c;
									var xOff = _v127.a.a;
									var yOff = _v127.b.a;
									return _Utils_Tuple2(
										_Utils_Tuple2(
											a,
											a + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, xOff)),
										_Utils_Tuple2(
											b,
											b + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, yOff)));
								} else {
									var _v128 = _v3.a;
									var _v129 = _v128.a;
									var a = _v128.b.a;
									var _v130 = _v3.b;
									var b = _v130.a.a;
									var _v131 = _v130.b;
									var _v132 = _v3.c;
									var xOff = _v132.a.a;
									var _v133 = _v132.b;
									return _Utils_Tuple2(
										_Utils_Tuple2(
											a,
											a + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, xOff)),
										_Utils_Tuple2(b, b));
								}
							} else {
								if (_v3.c.b.$ === 1) {
									var _v116 = _v3.a;
									var _v117 = _v116.a;
									var a = _v116.b.a;
									var _v118 = _v3.b;
									var b = _v118.a.a;
									var _v119 = _v118.b;
									var _v120 = _v3.c;
									var _v121 = _v120.a;
									var _v122 = _v120.b;
									return _Utils_Tuple2(
										_Utils_Tuple2(a, plane.e4.ef),
										_Utils_Tuple2(b, b));
								} else {
									var _v134 = _v3.a;
									var _v135 = _v134.a;
									var a = _v134.b.a;
									var _v136 = _v3.b;
									var b = _v136.a.a;
									var _v137 = _v136.b;
									var _v138 = _v3.c;
									var _v139 = _v138.a;
									var yOff = _v138.b.a;
									return _Utils_Tuple2(
										_Utils_Tuple2(a, a),
										_Utils_Tuple2(
											b,
											b + A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, yOff)));
								}
							}
						}
					}
				} else {
					if (!_v3.b.a.$) {
						if (!_v3.b.b.$) {
							var _v18 = _v3.a;
							var _v19 = _v18.a;
							var _v20 = _v18.b;
							var _v21 = _v3.b;
							var a = _v21.a.a;
							var b = _v21.b.a;
							return _Utils_Tuple2(
								_Utils_Tuple2(plane.e4.ac, plane.e4.ac),
								_Utils_Tuple2(a, b));
						} else {
							var _v22 = _v3.a;
							var _v23 = _v22.a;
							var _v24 = _v22.b;
							var _v25 = _v3.b;
							var a = _v25.a.a;
							var _v26 = _v25.b;
							return _Utils_Tuple2(
								_Utils_Tuple2(plane.e4.ac, plane.e4.ef),
								_Utils_Tuple2(a, a));
						}
					} else {
						if (!_v3.b.b.$) {
							var _v27 = _v3.a;
							var _v28 = _v27.a;
							var _v29 = _v27.b;
							var _v30 = _v3.b;
							var _v31 = _v30.a;
							var b = _v30.b.a;
							return _Utils_Tuple2(
								_Utils_Tuple2(plane.e4.ac, plane.e4.ef),
								_Utils_Tuple2(b, b));
						} else {
							var _v140 = _v3.a;
							var _v141 = _v140.a;
							var _v142 = _v140.b;
							var _v143 = _v3.b;
							var _v144 = _v143.a;
							var _v145 = _v143.b;
							return _Utils_Tuple2(
								_Utils_Tuple2(plane.e4.ac, plane.e4.ef),
								_Utils_Tuple2(plane.ck.ac, plane.ck.ef));
						}
					}
				}
			}
		}();
		var _v1 = _v0.a;
		var x1 = _v1.a;
		var x2 = _v1.b;
		var _v2 = _v0.b;
		var y1 = _v2.a;
		var y2 = _v2.b;
		var x1_ = x1 + A2($terezka$elm_charts$Internal$Svg$lengthInCartesianX, plane, config.m);
		var x2_ = x2 + A2($terezka$elm_charts$Internal$Svg$lengthInCartesianX, plane, config.m);
		var y1_ = y1 - A2($terezka$elm_charts$Internal$Svg$lengthInCartesianY, plane, config.n);
		var y2_ = y2 - A2($terezka$elm_charts$Internal$Svg$lengthInCartesianY, plane, config.n);
		var _v146 = (config.kk > 0) ? _Utils_Tuple2(
			A2(
				$terezka$elm_charts$Internal$Svg$lengthInCartesianX,
				plane,
				$elm$core$Basics$cos(angle) * config.kk),
			A2(
				$terezka$elm_charts$Internal$Svg$lengthInCartesianY,
				plane,
				$elm$core$Basics$sin(angle) * config.kk)) : _Utils_Tuple2(0, 0);
		var tickOffsetX = _v146.a;
		var tickOffsetY = _v146.b;
		var cmds = config.f ? _Utils_ap(
			(config.kk > 0) ? _List_fromArray(
				[
					A2($terezka$elm_charts$Internal$Commands$Move, x2_ + tickOffsetX, y2_ + tickOffsetY),
					A2($terezka$elm_charts$Internal$Commands$Line, x2_, y2_)
				]) : _List_fromArray(
				[
					A2($terezka$elm_charts$Internal$Commands$Move, x2_, y2_)
				]),
			_Utils_ap(
				config.fm ? _List_fromArray(
					[
						A2($terezka$elm_charts$Internal$Commands$Line, x2_, y1_),
						A2($terezka$elm_charts$Internal$Commands$Line, x1_, y1_)
					]) : _List_fromArray(
					[
						A2($terezka$elm_charts$Internal$Commands$Line, x1_, y1_)
					]),
				(config.kk > 0) ? _List_fromArray(
					[
						A2($terezka$elm_charts$Internal$Commands$Line, x1_ + tickOffsetX, y1_ + tickOffsetY)
					]) : _List_Nil)) : _Utils_ap(
			(config.kk > 0) ? _List_fromArray(
				[
					A2($terezka$elm_charts$Internal$Commands$Move, x1_ + tickOffsetX, y1_ + tickOffsetY),
					A2($terezka$elm_charts$Internal$Commands$Line, x1_, y1_)
				]) : _List_fromArray(
				[
					A2($terezka$elm_charts$Internal$Commands$Move, x1_, y1_)
				]),
			_Utils_ap(
				config.fm ? _List_fromArray(
					[
						A2($terezka$elm_charts$Internal$Commands$Line, x1_, y2_),
						A2($terezka$elm_charts$Internal$Commands$Line, x2_, y2_)
					]) : _List_fromArray(
					[
						A2($terezka$elm_charts$Internal$Commands$Line, x2_, y2_)
					]),
				(config.kk > 0) ? _List_fromArray(
					[
						A2($terezka$elm_charts$Internal$Commands$Line, x2_ + tickOffsetX, y2_ + tickOffsetY)
					]) : _List_Nil));
		return A4(
			$terezka$elm_charts$Internal$Svg$withAttrs,
			config.g,
			$elm$svg$Svg$path,
			_List_fromArray(
				[
					$elm$svg$Svg$Attributes$class('elm-charts__line'),
					$elm$svg$Svg$Attributes$fill('transparent'),
					$elm$svg$Svg$Attributes$stroke(config.U),
					$elm$svg$Svg$Attributes$strokeWidth(
					$elm$core$String$fromFloat(config.kM)),
					$elm$svg$Svg$Attributes$strokeOpacity(
					$elm$core$String$fromFloat(config.ao)),
					$elm$svg$Svg$Attributes$strokeDasharray(
					A2(
						$elm$core$String$join,
						' ',
						A2($elm$core$List$map, $elm$core$String$fromFloat, config.bZ))),
					$elm$svg$Svg$Attributes$d(
					A2($terezka$elm_charts$Internal$Commands$description, plane, cmds)),
					config.s ? $terezka$elm_charts$Internal$Svg$withinChartArea(plane) : $elm$svg$Svg$Attributes$class('')
				]),
			_List_Nil);
	});
var $terezka$elm_charts$Chart$Svg$line = F2(
	function (plane, edits) {
		return A2(
			$terezka$elm_charts$Internal$Svg$line,
			plane,
			A2($terezka$elm_charts$Internal$Helpers$apply, edits, $terezka$elm_charts$Internal$Svg$defaultLine));
	});
var $terezka$elm_charts$Chart$Attributes$size = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{eL: v});
	};
};
var $terezka$elm_charts$Chart$Attributes$width = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{kM: v});
	};
};
var $terezka$elm_charts$Chart$Attributes$x1 = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{
				bm: $elm$core$Maybe$Just(v)
			});
	};
};
var $terezka$elm_charts$Chart$Attributes$y1 = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{
				kQ: $elm$core$Maybe$Just(v)
			});
	};
};
var $terezka$elm_charts$Chart$grid = function (edits) {
	var config = A2(
		$terezka$elm_charts$Internal$Helpers$apply,
		edits,
		{U: '', bZ: _List_Nil, bu: false, kM: 0});
	var width = (!config.kM) ? (config.bu ? 0.5 : 1) : config.kM;
	var color = $elm$core$String$isEmpty(config.U) ? (config.bu ? $terezka$elm_charts$Internal$Helpers$darkGray : $terezka$elm_charts$Internal$Helpers$gray) : config.U;
	var toDot = F4(
		function (vs, p, x, y) {
			return (A2($elm$core$List$member, x, vs.bT) || A2($elm$core$List$member, y, vs.bU)) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(
				A5(
					$terezka$elm_charts$Chart$Svg$dot,
					p,
					function ($) {
						return $.e4;
					},
					function ($) {
						return $.ck;
					},
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$Attributes$color(color),
							$terezka$elm_charts$Chart$Attributes$size(width),
							$terezka$elm_charts$Chart$Attributes$circle
						]),
					{e4: x, ck: y}));
		});
	var toXGrid = F3(
		function (vs, p, v) {
			return A2($elm$core$List$member, v, vs.bT) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(
				A2(
					$terezka$elm_charts$Chart$Svg$line,
					p,
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$Attributes$color(color),
							$terezka$elm_charts$Chart$Attributes$width(width),
							$terezka$elm_charts$Chart$Attributes$x1(v),
							$terezka$elm_charts$Chart$Attributes$dashed(config.bZ)
						])));
		});
	var toYGrid = F3(
		function (vs, p, v) {
			return A2($elm$core$List$member, v, vs.bU) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(
				A2(
					$terezka$elm_charts$Chart$Svg$line,
					p,
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$Attributes$color(color),
							$terezka$elm_charts$Chart$Attributes$width(width),
							$terezka$elm_charts$Chart$Attributes$y1(v),
							$terezka$elm_charts$Chart$Attributes$dashed(config.bZ)
						])));
		});
	return $terezka$elm_charts$Chart$GridElement(
		F2(
			function (p, vs) {
				return A2(
					$elm$svg$Svg$g,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$class('elm-charts__grid')
						]),
					config.bu ? A2(
						$elm$core$List$concatMap,
						function (x) {
							return A2(
								$elm$core$List$filterMap,
								A3(toDot, vs, p, x),
								vs.ag);
						},
						vs.R) : _List_fromArray(
						[
							A2(
							$elm$svg$Svg$g,
							_List_fromArray(
								[
									$elm$svg$Svg$Attributes$class('elm-charts__x-grid')
								]),
							A2(
								$elm$core$List$filterMap,
								A2(toXGrid, vs, p),
								vs.R)),
							A2(
							$elm$svg$Svg$g,
							_List_fromArray(
								[
									$elm$svg$Svg$Attributes$class('elm-charts__y-grid')
								]),
							A2(
								$elm$core$List$filterMap,
								A2(toYGrid, vs, p),
								vs.ag))
						]));
			}));
};
var $terezka$elm_charts$Chart$addGridIfNone = function (elements) {
	var isGrid = function (el) {
		if (el.$ === 9) {
			return true;
		} else {
			return false;
		}
	};
	return A2($elm$core$List$any, isGrid, elements) ? elements : A2(
		$elm$core$List$cons,
		$terezka$elm_charts$Chart$grid(_List_Nil),
		elements);
};
var $terezka$elm_charts$Chart$addIndexes = F2(
	function (planeConfig, startIndex) {
		var toIndexedElements = F2(
			function (element, _v0) {
				var allElements = _v0.a;
				var index = _v0.b;
				switch (element.$) {
					case 0:
						var func = element.a;
						var _v2 = A2(func, planeConfig, index);
						var indexedElement = _v2.a;
						var nextIndex = _v2.b;
						return _Utils_Tuple2(
							_Utils_ap(
								allElements,
								_List_fromArray(
									[indexedElement])),
							nextIndex);
					case 11:
						var elements = element.a;
						return A3(
							$elm$core$List$foldl,
							toIndexedElements,
							_Utils_Tuple2(allElements, index),
							elements);
					default:
						return _Utils_Tuple2(
							_Utils_ap(
								allElements,
								_List_fromArray(
									[element])),
							index);
				}
			});
		return A2(
			$elm$core$List$foldl,
			toIndexedElements,
			_Utils_Tuple2(_List_Nil, startIndex));
	});
var $elm$svg$Svg$clipPath = $elm$svg$Svg$trustedNode('clipPath');
var $elm$json$Json$Decode$map3 = _Json_map3;
var $K_Adam$elm_dom$DOM$offsetHeight = A2($elm$json$Json$Decode$field, 'offsetHeight', $elm$json$Json$Decode$float);
var $K_Adam$elm_dom$DOM$offsetWidth = A2($elm$json$Json$Decode$field, 'offsetWidth', $elm$json$Json$Decode$float);
var $elm$json$Json$Decode$map4 = _Json_map4;
var $K_Adam$elm_dom$DOM$offsetLeft = A2($elm$json$Json$Decode$field, 'offsetLeft', $elm$json$Json$Decode$float);
var $K_Adam$elm_dom$DOM$offsetParent = F2(
	function (x, decoder) {
		return $elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2(
					$elm$json$Json$Decode$field,
					'offsetParent',
					$elm$json$Json$Decode$null(x)),
					A2($elm$json$Json$Decode$field, 'offsetParent', decoder)
				]));
	});
var $K_Adam$elm_dom$DOM$offsetTop = A2($elm$json$Json$Decode$field, 'offsetTop', $elm$json$Json$Decode$float);
var $K_Adam$elm_dom$DOM$scrollLeft = A2($elm$json$Json$Decode$field, 'scrollLeft', $elm$json$Json$Decode$float);
var $K_Adam$elm_dom$DOM$scrollTop = A2($elm$json$Json$Decode$field, 'scrollTop', $elm$json$Json$Decode$float);
var $K_Adam$elm_dom$DOM$position = F2(
	function (x, y) {
		return A2(
			$elm$json$Json$Decode$andThen,
			function (_v0) {
				var x_ = _v0.a;
				var y_ = _v0.b;
				return A2(
					$K_Adam$elm_dom$DOM$offsetParent,
					_Utils_Tuple2(x_, y_),
					A2($K_Adam$elm_dom$DOM$position, x_, y_));
			},
			A5(
				$elm$json$Json$Decode$map4,
				F4(
					function (scrollLeftP, scrollTopP, offsetLeftP, offsetTopP) {
						return _Utils_Tuple2((x + offsetLeftP) - scrollLeftP, (y + offsetTopP) - scrollTopP);
					}),
				$K_Adam$elm_dom$DOM$scrollLeft,
				$K_Adam$elm_dom$DOM$scrollTop,
				$K_Adam$elm_dom$DOM$offsetLeft,
				$K_Adam$elm_dom$DOM$offsetTop));
	});
var $K_Adam$elm_dom$DOM$boundingClientRect = A4(
	$elm$json$Json$Decode$map3,
	F3(
		function (_v0, width, height) {
			var x = _v0.a;
			var y = _v0.b;
			return {d1: height, ec: x, eX: y, kM: width};
		}),
	A2($K_Adam$elm_dom$DOM$position, 0, 0),
	$K_Adam$elm_dom$DOM$offsetWidth,
	$K_Adam$elm_dom$DOM$offsetHeight);
var $elm$json$Json$Decode$lazy = function (thunk) {
	return A2(
		$elm$json$Json$Decode$andThen,
		thunk,
		$elm$json$Json$Decode$succeed(0));
};
var $K_Adam$elm_dom$DOM$parentElement = function (decoder) {
	return A2($elm$json$Json$Decode$field, 'parentElement', decoder);
};
function $terezka$elm_charts$Internal$Svg$cyclic$decodePosition() {
	return $elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				$K_Adam$elm_dom$DOM$boundingClientRect,
				$elm$json$Json$Decode$lazy(
				function (_v0) {
					return $K_Adam$elm_dom$DOM$parentElement(
						$terezka$elm_charts$Internal$Svg$cyclic$decodePosition());
				})
			]));
}
var $terezka$elm_charts$Internal$Svg$decodePosition = $terezka$elm_charts$Internal$Svg$cyclic$decodePosition();
$terezka$elm_charts$Internal$Svg$cyclic$decodePosition = function () {
	return $terezka$elm_charts$Internal$Svg$decodePosition;
};
var $terezka$elm_charts$Internal$Coordinates$toCartesianX = F2(
	function (plane, value) {
		return plane.e4.f ? (($terezka$elm_charts$Internal$Coordinates$range(plane.e4) - A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, value - plane.e4.hL)) + plane.e4.ac) : (A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, plane, value - plane.e4.hL) + plane.e4.ac);
	});
var $terezka$elm_charts$Internal$Coordinates$toCartesianY = F2(
	function (plane, value) {
		return plane.ck.f ? (A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, value - plane.ck.hL) + plane.ck.ac) : (($terezka$elm_charts$Internal$Coordinates$range(plane.ck) - A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, plane, value - plane.ck.hL)) + plane.ck.ac);
	});
var $terezka$elm_charts$Internal$Svg$fromSvg = F2(
	function (plane, point) {
		return {
			e4: A2($terezka$elm_charts$Internal$Coordinates$toCartesianX, plane, point.e4),
			ck: A2($terezka$elm_charts$Internal$Coordinates$toCartesianY, plane, point.ck)
		};
	});
var $K_Adam$elm_dom$DOM$target = function (decoder) {
	return A2($elm$json$Json$Decode$field, 'target', decoder);
};
var $terezka$elm_charts$Internal$Svg$decoder = F2(
	function (plane, toMsg) {
		var handle = F3(
			function (mouseX, mouseY, box) {
				var yPrev = plane.ck;
				var xPrev = plane.e4;
				var widthPercent = box.kM / plane.e4.z;
				var heightPercent = box.d1 / plane.ck.z;
				var newPlane = _Utils_update(
					plane,
					{
						e4: _Utils_update(
							xPrev,
							{z: box.kM, hK: plane.e4.hK * widthPercent, hL: plane.e4.hL * widthPercent}),
						ck: _Utils_update(
							yPrev,
							{z: box.d1, hK: plane.ck.hK * heightPercent, hL: plane.ck.hL * heightPercent})
					});
				var searched = A2(
					$terezka$elm_charts$Internal$Svg$fromSvg,
					newPlane,
					{e4: mouseX - box.ec, ck: mouseY - box.eX});
				return A3(toMsg, plane, newPlane, searched);
			});
		return A4(
			$elm$json$Json$Decode$map3,
			handle,
			A2($elm$json$Json$Decode$field, 'pageX', $elm$json$Json$Decode$float),
			A2($elm$json$Json$Decode$field, 'pageY', $elm$json$Json$Decode$float),
			$K_Adam$elm_dom$DOM$target($terezka$elm_charts$Internal$Svg$decodePosition));
	});
var $elm$svg$Svg$Events$on = $elm$html$Html$Events$on;
var $elm$svg$Svg$svg = $elm$svg$Svg$trustedNode('svg');
var $elm$svg$Svg$Attributes$viewBox = _VirtualDom_attribute('viewBox');
var $terezka$elm_charts$Internal$Svg$container = F5(
	function (plane, config, below, chartEls, above) {
		var toEvent = function (event) {
			return A2(
				$elm$svg$Svg$Events$on,
				event.O,
				A2($terezka$elm_charts$Internal$Svg$decoder, plane, event.d$));
		};
		var svgAttrsSize = function () {
			var _v0 = config.bQ;
			if (!_v0.$) {
				var viewport = _v0.a;
				return _List_fromArray(
					[
						$elm$svg$Svg$Attributes$viewBox(
						'0 0 ' + ($elm$core$String$fromInt(viewport.kM) + (' ' + $elm$core$String$fromInt(viewport.d1)))),
						A2($elm$html$Html$Attributes$style, 'display', 'block')
					]);
			} else {
				return _List_fromArray(
					[
						$elm$svg$Svg$Attributes$viewBox(
						'0 0 ' + ($elm$core$String$fromFloat(plane.e4.z) + (' ' + $elm$core$String$fromFloat(plane.ck.z)))),
						A2($elm$html$Html$Attributes$style, 'display', 'block')
					]);
			}
		}();
		var htmlAttrsSize = _List_fromArray(
			[
				A2($elm$html$Html$Attributes$style, 'width', '100%'),
				A2($elm$html$Html$Attributes$style, 'height', '100%')
			]);
		var htmlAttrsDefault = _List_fromArray(
			[
				$elm$html$Html$Attributes$class('elm-charts__container-inner')
			]);
		var htmlAttrs = _Utils_ap(
			htmlAttrsDefault,
			_Utils_ap(htmlAttrsSize, config.b3));
		var chartPosition = _List_fromArray(
			[
				$elm$svg$Svg$Attributes$x(
				$elm$core$String$fromFloat(plane.e4.hL)),
				$elm$svg$Svg$Attributes$y(
				$elm$core$String$fromFloat(plane.ck.hL)),
				$elm$svg$Svg$Attributes$width(
				$elm$core$String$fromFloat(
					$terezka$elm_charts$Internal$Coordinates$innerWidth(plane))),
				$elm$svg$Svg$Attributes$height(
				$elm$core$String$fromFloat(
					$terezka$elm_charts$Internal$Coordinates$innerHeight(plane))),
				$elm$svg$Svg$Attributes$fill('transparent')
			]);
		var clipPathDefs = A2(
			$elm$svg$Svg$defs,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$svg$Svg$clipPath,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$id(
							$terezka$elm_charts$Internal$Coordinates$toId(plane))
						]),
					_List_fromArray(
						[
							A2($elm$svg$Svg$rect, chartPosition, _List_Nil)
						]))
				]));
		var catcher = A2(
			$elm$svg$Svg$rect,
			_Utils_ap(
				chartPosition,
				A2($elm$core$List$map, toEvent, config.gf)),
			_List_Nil);
		var chart = A2(
			$elm$svg$Svg$svg,
			_Utils_ap(svgAttrsSize, config.g),
			_Utils_ap(
				_List_fromArray(
					[clipPathDefs]),
				_Utils_ap(
					chartEls,
					_List_fromArray(
						[catcher]))));
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('elm-charts__container'),
					A2($elm$html$Html$Attributes$style, 'position', 'relative')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					htmlAttrs,
					_Utils_ap(
						below,
						_Utils_ap(
							_List_fromArray(
								[chart]),
							above)))
				]));
	});
var $terezka$elm_charts$Chart$Attributes$lowest = F2(
	function (v, edit) {
		return function (b) {
			return _Utils_update(
				b,
				{
					ac: A3(edit, v, b.ac, b.f5)
				});
		};
	});
var $terezka$elm_charts$Chart$Attributes$orLower = F3(
	function (least, real, _v0) {
		return (_Utils_cmp(real, least) > 0) ? least : real;
	});
var $terezka$elm_charts$Chart$definePlane = F2(
	function (config, elements) {
		var width = A2($elm$core$Basics$max, 1, (config.kM - config.u.ec) - config.u.eE);
		var toLimit = F5(
			function (length, marginMin, marginMax, min, max) {
				return {f4: max, f5: min, f: false, z: length, hK: marginMax, hL: marginMin, ef: max, ac: min};
			});
		var height = A2($elm$core$Basics$max, 1, (config.d1 - config.u.ds) - config.u.eX);
		var fixSingles = function (bs) {
			return _Utils_eq(bs.ac, bs.ef) ? _Utils_update(
				bs,
				{ef: bs.ac + 10}) : bs;
		};
		var collectLimits = F2(
			function (el, acc) {
				switch (el.$) {
					case 0:
						return acc;
					case 1:
						var lims = el.a;
						return _Utils_ap(
							acc,
							_List_fromArray(
								[lims]));
					case 2:
						var lims = el.a;
						return _Utils_ap(
							acc,
							_List_fromArray(
								[lims]));
					case 3:
						var lims = el.a;
						return _Utils_ap(
							acc,
							_List_fromArray(
								[lims]));
					case 4:
						return acc;
					case 5:
						return acc;
					case 6:
						return acc;
					case 7:
						return acc;
					case 8:
						return acc;
					case 9:
						return acc;
					case 10:
						return acc;
					case 11:
						var subs = el.a;
						return A3($elm$core$List$foldl, collectLimits, acc, subs);
					case 12:
						return acc;
					case 13:
						return acc;
					default:
						return acc;
				}
			});
		var limits_ = function (pos) {
			return function (_v5) {
				var x = _v5.e4;
				var y = _v5.ck;
				return {
					e4: fixSingles(x),
					ck: fixSingles(y)
				};
			}(
				{
					e4: A5(toLimit, width, config.X.ec, config.X.eE, pos.bm, pos.bS),
					ck: A5(toLimit, height, config.X.eX, config.X.ds, pos.kQ, pos.dl)
				});
		}(
			A2(
				$terezka$elm_charts$Internal$Coordinates$foldPosition,
				$elm$core$Basics$identity,
				A3($elm$core$List$foldl, collectLimits, _List_Nil, elements)));
		var calcRange = function () {
			var _v4 = config.ap;
			if (!_v4.b) {
				return limits_.e4;
			} else {
				var some = _v4;
				return A2($terezka$elm_charts$Internal$Helpers$apply, some, limits_.e4);
			}
		}();
		var calcDomain = function () {
			var _v3 = config.aj;
			if (!_v3.b) {
				return A2(
					$terezka$elm_charts$Internal$Helpers$apply,
					_List_fromArray(
						[
							A2($terezka$elm_charts$Chart$Attributes$lowest, 0, $terezka$elm_charts$Chart$Attributes$orLower)
						]),
					limits_.ck);
			} else {
				var some = _v3;
				return A2($terezka$elm_charts$Internal$Helpers$apply, some, limits_.ck);
			}
		}();
		var unpadded = {e4: calcRange, ck: calcDomain};
		var scalePadX = $terezka$elm_charts$Internal$Coordinates$scaleCartesianX(unpadded);
		var xMax = calcRange.ef + scalePadX(
			calcRange.f ? config.u.ec : config.u.eE);
		var xMin = calcRange.ac - scalePadX(
			calcRange.f ? config.u.eE : config.u.ec);
		var scalePadY = $terezka$elm_charts$Internal$Coordinates$scaleCartesianY(unpadded);
		var yMax = calcDomain.ef + scalePadY(
			calcDomain.f ? config.u.ds : config.u.eX);
		var yMin = calcDomain.ac - scalePadY(
			calcDomain.f ? config.u.eX : config.u.ds);
		var _v1 = function () {
			var _v2 = config.bQ;
			if (!_v2.$) {
				var vp = _v2.a;
				return _Utils_Tuple2(vp.kM / config.kM, vp.d1 / config.d1);
			} else {
				return _Utils_Tuple2(1, 1);
			}
		}();
		var ratioX = _v1.a;
		var ratioY = _v1.b;
		return {
			e4: _Utils_update(
				calcRange,
				{
					z: config.kM * ratioX,
					ef: A2($elm$core$Basics$max, xMin, xMax),
					ac: A2($elm$core$Basics$min, xMin, xMax)
				}),
			ck: _Utils_update(
				calcDomain,
				{
					z: config.d1 * ratioY,
					ef: A2($elm$core$Basics$max, yMin, yMax),
					ac: A2($elm$core$Basics$min, yMin, yMax)
				})
		};
	});
var $terezka$elm_charts$Chart$getItems = F3(
	function (topLevel, plane, elements) {
		var toItems = F2(
			function (el, acc) {
				switch (el.$) {
					case 0:
						return acc;
					case 1:
						var item = el.b;
						return _Utils_ap(
							acc,
							A2(item, topLevel, plane));
					case 2:
						var item = el.b;
						return _Utils_ap(
							acc,
							A2(item, topLevel, plane));
					case 3:
						var item = el.b;
						return _Utils_ap(
							acc,
							_List_fromArray(
								[
									A2(item, topLevel, plane)
								]));
					case 4:
						var func = el.a;
						return acc;
					case 5:
						return acc;
					case 6:
						return acc;
					case 7:
						return acc;
					case 8:
						return acc;
					case 9:
						return acc;
					case 10:
						return acc;
					case 11:
						var subs = el.a;
						return A3($elm$core$List$foldl, toItems, acc, subs);
					case 12:
						var items = el.b;
						return _Utils_ap(
							acc,
							items(topLevel));
					case 13:
						return acc;
					default:
						return acc;
				}
			});
		return A3($elm$core$List$foldl, toItems, _List_Nil, elements);
	});
var $terezka$elm_charts$Chart$getLegends = function (elements) {
	var toLegends = F2(
		function (el, acc) {
			switch (el.$) {
				case 0:
					return acc;
				case 1:
					var legends = el.c;
					return _Utils_ap(acc, legends);
				case 2:
					var legends = el.c;
					return _Utils_ap(acc, legends);
				case 3:
					return acc;
				case 4:
					return acc;
				case 5:
					return acc;
				case 6:
					return acc;
				case 7:
					return acc;
				case 8:
					return acc;
				case 9:
					return acc;
				case 10:
					return acc;
				case 11:
					var subs = el.a;
					return A3($elm$core$List$foldl, toLegends, acc, subs);
				case 12:
					var legends = el.c;
					return _Utils_ap(acc, legends);
				case 13:
					return acc;
				default:
					return acc;
			}
		});
	return A3($elm$core$List$foldl, toLegends, _List_Nil, elements);
};
var $terezka$elm_charts$Chart$TickValues = F4(
	function (xAxis, yAxis, xs, ys) {
		return {bT: xAxis, R: xs, bU: yAxis, ag: ys};
	});
var $terezka$elm_charts$Chart$getTickValues = F3(
	function (plane, items, elements) {
		var toValues = F2(
			function (el, acc) {
				switch (el.$) {
					case 0:
						return acc;
					case 1:
						return acc;
					case 2:
						var func = el.d;
						return A2(func, plane, acc);
					case 3:
						return acc;
					case 4:
						var func = el.a;
						return A2(func, plane, acc);
					case 5:
						var func = el.a;
						return A2(func, plane, acc);
					case 6:
						var toC = el.a;
						var func = el.b;
						return A3(
							func,
							plane,
							toC(plane),
							acc);
					case 7:
						var toC = el.a;
						var func = el.b;
						return A3(
							func,
							plane,
							toC(plane),
							acc);
					case 8:
						var toC = el.a;
						var func = el.b;
						return A3(
							func,
							plane,
							toC(plane),
							acc);
					case 10:
						var func = el.a;
						return A3(
							$elm$core$List$foldl,
							toValues,
							acc,
							A2(func, plane, items));
					case 9:
						return acc;
					case 11:
						var subs = el.a;
						return A3($elm$core$List$foldl, toValues, acc, subs);
					case 12:
						return acc;
					case 13:
						return acc;
					default:
						return acc;
				}
			});
		return A3(
			$elm$core$List$foldl,
			toValues,
			A4($terezka$elm_charts$Chart$TickValues, _List_Nil, _List_Nil, _List_Nil, _List_Nil),
			elements);
	});
var $terezka$elm_charts$Chart$viewElements = F6(
	function (topLevel, plane, tickValues, allItems, allLegends, elements) {
		var viewOne = F2(
			function (el, _v0) {
				var before = _v0.a;
				var chart_ = _v0.b;
				var after = _v0.c;
				switch (el.$) {
					case 0:
						return _Utils_Tuple3(before, chart_, after);
					case 1:
						var view = el.d;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								A2(view, topLevel, plane),
								chart_),
							after);
					case 2:
						var view = el.e;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								A2(view, topLevel, plane),
								chart_),
							after);
					case 3:
						var view = el.c;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								A2(view, topLevel, plane),
								chart_),
							after);
					case 4:
						var view = el.b;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								view(plane),
								chart_),
							after);
					case 5:
						var view = el.b;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								view(plane),
								chart_),
							after);
					case 6:
						var toC = el.a;
						var view = el.c;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								A2(
									view,
									plane,
									toC(plane)),
								chart_),
							after);
					case 7:
						var toC = el.a;
						var view = el.c;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								A2(
									view,
									plane,
									toC(plane)),
								chart_),
							after);
					case 8:
						var toC = el.a;
						var view = el.c;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								A2(
									view,
									plane,
									toC(plane)),
								chart_),
							after);
					case 9:
						var view = el.a;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								A2(view, plane, tickValues),
								chart_),
							after);
					case 10:
						var func = el.a;
						return A3(
							$elm$core$List$foldr,
							viewOne,
							_Utils_Tuple3(before, chart_, after),
							A2(func, plane, allItems));
					case 11:
						var els = el.a;
						return A3(
							$elm$core$List$foldr,
							viewOne,
							_Utils_Tuple3(before, chart_, after),
							els);
					case 12:
						var view = el.d;
						return function (_v2) {
							var b = _v2.a;
							var c = _v2.b;
							var e = _v2.c;
							return _Utils_Tuple3(
								_Utils_ap(b, before),
								_Utils_ap(c, chart_),
								_Utils_ap(e, after));
						}(
							view(topLevel));
					case 13:
						var view = el.a;
						return _Utils_Tuple3(
							before,
							A2(
								$elm$core$List$cons,
								view(plane),
								chart_),
							after);
					default:
						var view = el.a;
						return _Utils_Tuple3(
							($elm$core$List$length(chart_) > 0) ? A2(
								$elm$core$List$cons,
								A2(view, plane, allLegends),
								before) : before,
							chart_,
							($elm$core$List$length(chart_) > 0) ? after : A2(
								$elm$core$List$cons,
								A2(view, plane, allLegends),
								after));
				}
			});
		return A3(
			$elm$core$List$foldr,
			viewOne,
			_Utils_Tuple3(_List_Nil, _List_Nil, _List_Nil),
			elements);
	});
var $terezka$elm_charts$Chart$chartAndPlane = F2(
	function (edits, unindexedElements) {
		var config = A2(
			$terezka$elm_charts$Internal$Helpers$apply,
			edits,
			{
				g: _List_fromArray(
					[
						$elm$svg$Svg$Attributes$style('overflow: visible;')
					]),
				aj: _List_Nil,
				gf: _List_Nil,
				d1: 300,
				b3: _List_Nil,
				X: {ds: 0, ec: 0, eE: 0, eX: 0},
				u: {ds: 0, ec: 0, eE: 0, eX: 0},
				ap: _List_Nil,
				bQ: $elm$core$Maybe$Nothing,
				kM: 300
			});
		var planeConfig = {aj: config.aj, d1: config.d1, X: config.X, u: config.u, ap: config.ap, bQ: config.bQ, kM: config.kM};
		var _v0 = A3($terezka$elm_charts$Chart$addIndexes, planeConfig, 0, unindexedElements);
		var indexedElements = _v0.a;
		var elements = $terezka$elm_charts$Chart$addGridIfNone(indexedElements);
		var legends = $terezka$elm_charts$Chart$getLegends(elements);
		var plane = A2($terezka$elm_charts$Chart$definePlane, planeConfig, elements);
		var items = A3($terezka$elm_charts$Chart$getItems, plane, plane, elements);
		var toEvent = function (_v3) {
			var event_ = _v3;
			var _v2 = event_.f7;
			var decoder = _v2;
			return A2(
				$terezka$elm_charts$Internal$Svg$Event,
				event_.O,
				decoder(items));
		};
		var tickValues = A3($terezka$elm_charts$Chart$getTickValues, plane, items, elements);
		var _v1 = A6($terezka$elm_charts$Chart$viewElements, plane, plane, tickValues, items, legends, elements);
		var beforeEls = _v1.a;
		var chartEls = _v1.b;
		var afterEls = _v1.c;
		return _Utils_Tuple2(
			A5(
				$terezka$elm_charts$Internal$Svg$container,
				plane,
				{
					g: config.g,
					gf: A2($elm$core$List$map, toEvent, config.gf),
					b3: config.b3,
					bQ: config.bQ
				},
				beforeEls,
				chartEls,
				afterEls),
			plane);
	});
var $terezka$elm_charts$Chart$chart = F2(
	function (edits, unindexedElements) {
		return A2($terezka$elm_charts$Chart$chartAndPlane, edits, unindexedElements).a;
	});
var $terezka$elm_charts$Chart$Attributes$format = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{
				M: $elm$core$Maybe$Just(v)
			});
	};
};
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
var $author$project$DeliveredCharts$chunksOf3 = function (chars) {
	if (!chars.b) {
		return _List_Nil;
	} else {
		return A2(
			$elm$core$List$cons,
			A2($elm$core$List$take, 3, chars),
			$author$project$DeliveredCharts$chunksOf3(
				A2($elm$core$List$drop, 3, chars)));
	}
};
var $elm$core$String$fromList = _String_fromList;
var $elm$core$String$reverse = _String_reverse;
var $elm$core$String$foldr = _String_foldr;
var $elm$core$String$toList = function (string) {
	return A3($elm$core$String$foldr, $elm$core$List$cons, _List_Nil, string);
};
var $author$project$DeliveredCharts$groupThousands = function (digits) {
	return A2(
		$elm$core$String$join,
		',',
		$elm$core$List$reverse(
			A2(
				$elm$core$List$map,
				A2($elm$core$Basics$composeR, $elm$core$List$reverse, $elm$core$String$fromList),
				$author$project$DeliveredCharts$chunksOf3(
					$elm$core$String$toList(
						$elm$core$String$reverse(digits))))));
};
var $author$project$DeliveredCharts$formatValue = F2(
	function (decimals, v) {
		if (decimals <= 0) {
			return $author$project$DeliveredCharts$groupThousands(
				$elm$core$String$fromInt(
					$elm$core$Basics$abs(
						$elm$core$Basics$round(v))));
		} else {
			var factor = A2($elm$core$Basics$pow, 10, decimals);
			var scaled = $elm$core$Basics$round(v * factor);
			var whole = $elm$core$Basics$floor(scaled / factor);
			var fracDigits = A3(
				$elm$core$String$padLeft,
				decimals,
				'0',
				$elm$core$String$fromInt(
					$elm$core$Basics$round(scaled - (whole * factor))));
			return $elm$core$String$fromInt(whole) + ('.' + fracDigits);
		}
	});
var $terezka$elm_charts$Internal$Events$Decoder = $elm$core$Basics$identity;
var $terezka$elm_charts$Internal$Svg$closestPoint = F2(
	function (pos, searched) {
		return {
			e4: A3($elm$core$Basics$clamp, pos.bm, pos.bS, searched.e4),
			ck: A3($elm$core$Basics$clamp, pos.kQ, pos.dl, searched.ck)
		};
	});
var $terezka$elm_charts$Internal$Svg$distanceX = F3(
	function (plane, searched, point) {
		return $elm$core$Basics$abs(
			A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, point.e4) - A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, searched.e4));
	});
var $terezka$elm_charts$Internal$Svg$distanceY = F3(
	function (plane, searched, point) {
		return $elm$core$Basics$abs(
			A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, point.ck) - A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, searched.ck));
	});
var $terezka$elm_charts$Internal$Svg$distancePoints = F3(
	function (plane, searched, point) {
		return A2(
			$elm$core$Basics$pow,
			A3($terezka$elm_charts$Internal$Svg$distanceX, plane, searched, point),
			2) + A2(
			$elm$core$Basics$pow,
			A3($terezka$elm_charts$Internal$Svg$distanceY, plane, searched, point),
			2);
	});
var $terezka$elm_charts$Internal$Svg$keepOne = function (toPosition) {
	var toArea = function (a) {
		return function (pos) {
			return (pos.bm - pos.bS) * (pos.kQ - pos.dl);
		}(
			toPosition(a));
	};
	var func = F2(
		function (one, acc) {
			var _v0 = $elm$core$List$head(acc);
			if (_v0.$ === 1) {
				return _List_fromArray(
					[one]);
			} else {
				var other = _v0.a;
				return _Utils_eq(
					toPosition(other),
					toPosition(one)) ? A2($elm$core$List$cons, one, acc) : ((_Utils_cmp(
					toArea(other),
					toArea(one)) > 0) ? _List_fromArray(
					[one]) : acc);
			}
		});
	return A2(
		$elm$core$Basics$composeR,
		A2($elm$core$List$foldr, func, _List_Nil),
		$elm$core$List$reverse);
};
var $terezka$elm_charts$Internal$Svg$getNearest = F5(
	function (toPosition, items, _v0, plane, searched) {
		var toPoint = function (i) {
			return A2(
				$terezka$elm_charts$Internal$Svg$closestPoint,
				toPosition(i),
				searched);
		};
		var distance = function (item) {
			return A3(
				$terezka$elm_charts$Internal$Svg$distancePoints,
				plane,
				searched,
				toPoint(item));
		};
		var getClosest = F2(
			function (item, allClosest) {
				var _v1 = $elm$core$List$head(allClosest);
				if (!_v1.$) {
					var closest = _v1.a;
					return _Utils_eq(
						toPoint(closest),
						toPoint(item)) ? A2($elm$core$List$cons, item, allClosest) : ((_Utils_cmp(
						distance(closest),
						distance(item)) > 0) ? _List_fromArray(
						[item]) : allClosest);
				} else {
					return _List_fromArray(
						[item]);
				}
			});
		return A2(
			$terezka$elm_charts$Internal$Svg$keepOne,
			toPosition,
			A3($elm$core$List$foldl, getClosest, _List_Nil, items));
	});
var $terezka$elm_charts$Internal$Events$getNearest = function (grouping) {
	var toPos = grouping.a;
	return F4(
		function (items, oldPlane, plane, searched) {
			var groups = A2($terezka$elm_charts$Internal$Many$apply, grouping, items);
			return A5($terezka$elm_charts$Internal$Svg$getNearest, toPos, groups, oldPlane, plane, searched);
		});
};
var $terezka$elm_charts$Chart$Events$getNearest = $terezka$elm_charts$Internal$Events$getNearest;
var $terezka$elm_charts$Chart$Attributes$height = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{d1: v});
	};
};
var $terezka$elm_charts$Chart$Attributes$margin = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{X: v});
	};
};
var $terezka$elm_charts$Chart$Attributes$moveDown = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{n: config.n + v});
	};
};
var $terezka$elm_charts$Internal$Property$Stacked = function (a) {
	return {$: 1, a: a};
};
var $terezka$elm_charts$Internal$Property$name = F2(
	function (newName, property) {
		var update = function (config) {
			return _Utils_update(
				config,
				{
					eW: $elm$core$Maybe$Just(newName)
				});
		};
		if (!property.$) {
			var config = property.a;
			return $terezka$elm_charts$Internal$Property$NotStacked(
				update(config));
		} else {
			var configs = property.a;
			return $terezka$elm_charts$Internal$Property$Stacked(
				A2($elm$core$List$map, update, configs));
		}
	});
var $terezka$elm_charts$Chart$named = function (name) {
	return $terezka$elm_charts$Internal$Property$name(name);
};
var $terezka$elm_charts$Internal$Events$getCoords = F4(
	function (_v0, _v1, _v2, searched) {
		return searched;
	});
var $terezka$elm_charts$Chart$Events$getCoords = $terezka$elm_charts$Internal$Events$getCoords;
var $terezka$elm_charts$Internal$Events$map = F2(
	function (f, _v0) {
		var a = _v0;
		return F4(
			function (ps, s, p1, p2) {
				return f(
					A4(a, ps, s, p1, p2));
			});
	});
var $terezka$elm_charts$Chart$Events$map = $terezka$elm_charts$Internal$Events$map;
var $terezka$elm_charts$Internal$Events$Event = $elm$core$Basics$identity;
var $terezka$elm_charts$Internal$Events$on = F2(
	function (name, decoder) {
		return function (config) {
			return _Utils_update(
				config,
				{
					gf: A2(
						$elm$core$List$cons,
						{f7: decoder, O: name},
						config.gf)
				});
		};
	});
var $terezka$elm_charts$Chart$Events$on = $terezka$elm_charts$Internal$Events$on;
var $terezka$elm_charts$Chart$Events$onMouseLeave = function (onMsg) {
	return A2(
		$terezka$elm_charts$Chart$Events$on,
		'mouseleave',
		A2(
			$terezka$elm_charts$Chart$Events$map,
			$elm$core$Basics$always(onMsg),
			$terezka$elm_charts$Chart$Events$getCoords));
};
var $terezka$elm_charts$Chart$Events$onMouseMove = F2(
	function (onMsg, decoder) {
		return A2(
			$terezka$elm_charts$Chart$Events$on,
			'mousemove',
			A2($terezka$elm_charts$Chart$Events$map, onMsg, decoder));
	});
var $elm$svg$Svg$Attributes$preserveAspectRatio = _VirtualDom_attribute('preserveAspectRatio');
var $terezka$elm_charts$Chart$Attributes$rotate = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{w: config.w + v});
	};
};
var $elm$core$List$sum = function (numbers) {
	return A3($elm$core$List$foldl, $elm$core$Basics$add, 0, numbers);
};
var $terezka$elm_charts$Internal$Property$stacked = function (properties) {
	var toYSum = F2(
		function (toYs, datum) {
			var yValues = A2(
				$elm$core$List$filterMap,
				function (toY) {
					return toY(datum);
				},
				toYs);
			var isYValueMissing = !_Utils_eq(
				$elm$core$List$length(yValues),
				$elm$core$List$length(toYs));
			return isYValueMissing ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(
				$elm$core$List$sum(yValues));
		});
	var stack = F3(
		function (list, toYs, result) {
			stack:
			while (true) {
				if (list.b) {
					var config = list.a;
					var rest = list.b;
					var toYs_ = A2($elm$core$List$cons, config.ch, toYs);
					var $temp$list = rest,
						$temp$toYs = toYs_,
						$temp$result = A2(
						$elm$core$List$cons,
						_Utils_update(
							config,
							{
								bL: toYSum(toYs_)
							}),
						result);
					list = $temp$list;
					toYs = $temp$toYs;
					result = $temp$result;
					continue stack;
				} else {
					return result;
				}
			}
		});
	var configs = A2(
		$elm$core$List$concatMap,
		$terezka$elm_charts$Internal$Property$toConfigs,
		$elm$core$List$reverse(properties));
	return $terezka$elm_charts$Internal$Property$Stacked(
		A3(stack, configs, _List_Nil, _List_Nil));
};
var $terezka$elm_charts$Chart$stacked = $terezka$elm_charts$Internal$Property$stacked;
var $terezka$elm_charts$Internal$Item$getLimitsIn = F2(
	function (plane, _v0) {
		var item = _v0.b;
		return A3($terezka$elm_charts$Internal$Coordinates$convertPos, plane, item.hp, item.E);
	});
var $terezka$elm_charts$Chart$HtmlElement = function (a) {
	return {$: 14, a: a};
};
var $terezka$elm_charts$Chart$html = function (func) {
	return $terezka$elm_charts$Chart$HtmlElement(
		F2(
			function (p, _v0) {
				return func(p);
			}));
};
var $terezka$elm_charts$Internal$Svg$defaultTooltip = {a2: true, fe: 'white', K: '#D8D8D8', ga: $elm$core$Maybe$Nothing, gq: $elm$core$Maybe$Nothing, d1: 0, c: 8, kM: 0};
var $terezka$elm_charts$Internal$Svg$Bottom = 3;
var $terezka$elm_charts$Internal$Svg$Left = 1;
var $terezka$elm_charts$Internal$Svg$Right = 2;
var $terezka$elm_charts$Internal$Svg$Top = 0;
var $elm$core$Basics$ge = _Utils_ge;
var $terezka$elm_charts$Internal$Coordinates$left = function (pos) {
	return {e4: pos.bm, ck: pos.kQ + ((pos.dl - pos.kQ) / 2)};
};
var $elm$virtual_dom$VirtualDom$node = function (tag) {
	return _VirtualDom_node(
		_VirtualDom_noScript(tag));
};
var $elm$html$Html$node = $elm$virtual_dom$VirtualDom$node;
var $terezka$elm_charts$Internal$Svg$positionHtml = F7(
	function (plane, x, y, xOff, yOff, attrs, content) {
		var yPercentage = ((A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, y) - yOff) * 100) / plane.ck.z;
		var xPercentage = ((A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, x) + xOff) * 100) / plane.e4.z;
		var posititonStyles = _List_fromArray(
			[
				A2(
				$elm$html$Html$Attributes$style,
				'left',
				$elm$core$String$fromFloat(xPercentage) + '%'),
				A2(
				$elm$html$Html$Attributes$style,
				'top',
				$elm$core$String$fromFloat(yPercentage) + '%'),
				A2($elm$html$Html$Attributes$style, 'margin-right', '-400px'),
				A2($elm$html$Html$Attributes$style, 'position', 'absolute')
			]);
		return A2(
			$elm$html$Html$div,
			_Utils_ap(posititonStyles, attrs),
			content);
	});
var $terezka$elm_charts$Internal$Coordinates$right = function (pos) {
	return {e4: pos.bS, ck: pos.kQ + ((pos.dl - pos.kQ) / 2)};
};
var $terezka$elm_charts$Internal$Svg$tooltipPointerStyle = F4(
	function (direction, className, background, borderColor) {
		var config = function () {
			switch (direction) {
				case 0:
					return {aH: 'right', ai: 'top', at: 'left'};
				case 3:
					return {aH: 'right', ai: 'bottom', at: 'left'};
				case 1:
					return {aH: 'bottom', ai: 'left', at: 'top'};
				case 2:
					return {aH: 'bottom', ai: 'right', at: 'top'};
				case 4:
					return {aH: 'bottom', ai: 'left', at: 'top'};
				default:
					return {aH: 'right', ai: 'top', at: 'left'};
			}
		}();
		return '\n  .' + (className + (':before, .' + (className + (':after {\n    content: "";\n    position: absolute;\n    border-' + (config.at + (': 5px solid transparent;\n    border-' + (config.aH + (': 5px solid transparent;\n    ' + (config.ai + (': 100%;\n    ' + (config.at + (': 50%;\n    margin-' + (config.at + (': -5px;\n  }\n\n  .' + (className + (':after {\n    border-' + (config.ai + (': 5px solid ' + (background + (';\n    margin-' + (config.ai + (': -1px;\n    z-index: 1;\n    height: 0px;\n  }\n\n  .' + (className + (':before {\n    border-' + (config.ai + (': 5px solid ' + (borderColor + ';\n    height: 0px;\n  }\n  ')))))))))))))))))))))))))));
	});
var $terezka$elm_charts$Internal$Coordinates$top = function (pos) {
	return {e4: pos.bm + ((pos.bS - pos.bm) / 2), ck: pos.dl};
};
var $terezka$elm_charts$Internal$Svg$tooltip = F5(
	function (plane, pos, config, htmlAttrs, content) {
		var distanceTop = A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, pos.dl);
		var distanceRight = plane.e4.z - A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, pos.bm);
		var distanceLeft = A2($terezka$elm_charts$Internal$Coordinates$toSVGX, plane, pos.bS);
		var distanceBottom = plane.ck.z - A2($terezka$elm_charts$Internal$Coordinates$toSVGY, plane, pos.kQ);
		var direction = function () {
			var _v5 = config.ga;
			if (!_v5.$) {
				switch (_v5.a) {
					case 4:
						var _v6 = _v5.a;
						return (config.kM > 0) ? ((_Utils_cmp(distanceLeft, config.kM + config.c) > 0) ? 1 : 2) : ((_Utils_cmp(distanceLeft, distanceRight) > 0) ? 1 : 2);
					case 5:
						var _v7 = _v5.a;
						return (config.d1 > 0) ? ((_Utils_cmp(distanceTop, config.d1 + config.c) > 0) ? 0 : 3) : ((_Utils_cmp(distanceTop, distanceBottom) > 0) ? 0 : 3);
					default:
						var dir = _v5.a;
						return dir;
				}
			} else {
				var isLargest = function (a) {
					return $elm$core$List$all(
						function (b) {
							return _Utils_cmp(a, b) > -1;
						});
				};
				return A2(
					isLargest,
					distanceTop,
					_List_fromArray(
						[distanceBottom, distanceLeft, distanceRight])) ? 0 : (A2(
					isLargest,
					distanceBottom,
					_List_fromArray(
						[distanceTop, distanceLeft, distanceRight])) ? 3 : (A2(
					isLargest,
					distanceLeft,
					_List_fromArray(
						[distanceTop, distanceBottom, distanceRight])) ? 1 : 2));
			}
		}();
		var focalPoint = function () {
			var _v2 = config.gq;
			if (!_v2.$) {
				var focal = _v2.a;
				switch (direction) {
					case 0:
						return $terezka$elm_charts$Internal$Coordinates$top(
							focal(pos));
					case 3:
						return $terezka$elm_charts$Internal$Coordinates$bottom(
							focal(pos));
					case 1:
						return $terezka$elm_charts$Internal$Coordinates$left(
							focal(pos));
					case 2:
						return $terezka$elm_charts$Internal$Coordinates$right(
							focal(pos));
					case 4:
						return $terezka$elm_charts$Internal$Coordinates$left(
							focal(pos));
					default:
						return $terezka$elm_charts$Internal$Coordinates$right(
							focal(pos));
				}
			} else {
				switch (direction) {
					case 0:
						return $terezka$elm_charts$Internal$Coordinates$top(pos);
					case 3:
						return $terezka$elm_charts$Internal$Coordinates$bottom(pos);
					case 1:
						return $terezka$elm_charts$Internal$Coordinates$left(pos);
					case 2:
						return $terezka$elm_charts$Internal$Coordinates$right(pos);
					case 4:
						return $terezka$elm_charts$Internal$Coordinates$left(pos);
					default:
						return $terezka$elm_charts$Internal$Coordinates$right(pos);
				}
			}
		}();
		var arrowWidth = config.a2 ? 4 : 0;
		var _v0 = function () {
			switch (direction) {
				case 0:
					return {aM: 'elm-charts__tooltip-top', a_: 'translate(-50%, -100%)', m: 0, n: config.c + arrowWidth};
				case 3:
					return {aM: 'elm-charts__tooltip-bottom', a_: 'translate(-50%, 0%)', m: 0, n: (-config.c) - arrowWidth};
				case 1:
					return {aM: 'elm-charts__tooltip-left', a_: 'translate(-100%, -50%)', m: (-config.c) - arrowWidth, n: 0};
				case 2:
					return {aM: 'elm-charts__tooltip-right', a_: 'translate(0, -50%)', m: config.c + arrowWidth, n: 0};
				case 4:
					return {aM: 'elm-charts__tooltip-leftOrRight', a_: 'translate(0, -50%)', m: (-config.c) - arrowWidth, n: 0};
				default:
					return {aM: 'elm-charts__tooltip-topOrBottom', a_: 'translate(-50%, -100%)', m: 0, n: config.c + arrowWidth};
			}
		}();
		var xOff = _v0.m;
		var yOff = _v0.n;
		var transformation = _v0.a_;
		var className = _v0.aM;
		var children = config.a2 ? A2(
			$elm$core$List$cons,
			A3(
				$elm$html$Html$node,
				'style',
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text(
						A4($terezka$elm_charts$Internal$Svg$tooltipPointerStyle, direction, className, config.fe, config.K))
					])),
			content) : content;
		var attributes = _Utils_ap(
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(className),
					A2($elm$html$Html$Attributes$style, 'transform', transformation),
					A2($elm$html$Html$Attributes$style, 'padding', '5px 8px'),
					A2($elm$html$Html$Attributes$style, 'background', config.fe),
					A2($elm$html$Html$Attributes$style, 'border', '1px solid ' + config.K),
					A2($elm$html$Html$Attributes$style, 'border-radius', '3px'),
					A2($elm$html$Html$Attributes$style, 'pointer-events', 'none')
				]),
			htmlAttrs);
		return A2(
			$elm$html$Html$map,
			$elm$core$Basics$never,
			A7($terezka$elm_charts$Internal$Svg$positionHtml, plane, focalPoint.e4, focalPoint.ck, xOff, yOff, attributes, children));
	});
var $terezka$elm_charts$Chart$Svg$tooltip = F3(
	function (plane, pos, edits) {
		return A3(
			$terezka$elm_charts$Internal$Svg$tooltip,
			plane,
			pos,
			A2($terezka$elm_charts$Internal$Helpers$apply, edits, $terezka$elm_charts$Internal$Svg$defaultTooltip));
	});
var $terezka$elm_charts$Chart$tooltip = F4(
	function (i, edits, attrs_, content) {
		return $terezka$elm_charts$Chart$html(
			function (p) {
				var pos = A2($terezka$elm_charts$Internal$Item$getLimitsIn, p, i);
				var content_ = _Utils_eq(content, _List_Nil) ? $terezka$elm_charts$Internal$Item$tooltip(i) : content;
				return A3($terezka$elm_charts$Internal$Svg$isWithinPlane, p, pos.bm, pos.dl) ? A5(
					$terezka$elm_charts$Chart$Svg$tooltip,
					p,
					A2($terezka$elm_charts$Internal$Item$getPositionIn, p, i),
					edits,
					attrs_,
					content_) : $elm$html$Html$text('');
			});
	});
var $terezka$elm_charts$Chart$Item$getData = $terezka$elm_charts$Internal$Item$getDatum;
var $terezka$elm_charts$Internal$Item$getName = function (_v0) {
	var meta = _v0.a;
	var _v1 = meta.O;
	if (!_v1.$) {
		var name = _v1.a;
		return name;
	} else {
		return 'Property #' + $elm$core$String$fromInt(meta.hb.e7 + 1);
	}
};
var $terezka$elm_charts$Chart$Item$getName = $terezka$elm_charts$Internal$Item$getName;
var $author$project$DeliveredCharts$tooltipText = F3(
	function (seriesList, decimals, item) {
		var name = $terezka$elm_charts$Chart$Item$getName(item);
		var datum = $terezka$elm_charts$Chart$Item$getData(item);
		var value = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				function (s) {
					return s.S(datum);
				},
				$elm$core$List$head(
					A2(
						$elm$core$List$filter,
						function (s) {
							return _Utils_eq(s.O, name);
						},
						seriesList))));
		return ($elm$core$List$length(seriesList) > 1) ? (datum.kG + (' \u2014 ' + (name + (': ' + A2($author$project$DeliveredCharts$formatValue, decimals, value))))) : (datum.kG + (': ' + A2($author$project$DeliveredCharts$formatValue, decimals, value)));
	});
var $author$project$DeliveredCharts$viewLegendItem = F2(
	function (color, name) {
		return A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('chart-legend-item')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('chart-legend-swatch'),
							A2($elm$html$Html$Attributes$style, 'background-color', color)
						]),
					_List_Nil),
					$elm$html$Html$text(name)
				]));
	});
var $author$project$DeliveredCharts$viewLegend = function (seriesList) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('chart-legend')
			]),
		A2(
			$elm$core$List$map,
			function (s) {
				return A2($author$project$DeliveredCharts$viewLegendItem, s.U, s.O);
			},
			seriesList));
};
var $terezka$elm_charts$Chart$Attributes$withGrid = function (config) {
	return _Utils_update(
		config,
		{l: true});
};
var $terezka$elm_charts$Internal$Svg$Floats = {$: 0};
var $terezka$elm_charts$Chart$LabelsElement = F3(
	function (a, b, c) {
		return {$: 7, a: a, b: b, c: c};
	});
var $terezka$elm_charts$Internal$Svg$Start = 1;
var $terezka$elm_charts$Internal$Svg$Generator = $elm$core$Basics$identity;
var $terezka$intervals$Intervals$Around = function (a) {
	return {$: 1, a: a};
};
var $terezka$intervals$Intervals$around = $terezka$intervals$Intervals$Around;
var $terezka$intervals$Intervals$ceilingTo = F2(
	function (prec, number) {
		return prec * $elm$core$Basics$ceiling(number / prec);
	});
var $terezka$intervals$Intervals$getBeginning = F2(
	function (min, interval) {
		var multiple = min / interval;
		return _Utils_eq(
			multiple,
			$elm$core$Basics$round(multiple)) ? min : A2($terezka$intervals$Intervals$ceilingTo, interval, min);
	});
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
var $elm$core$String$padRight = F3(
	function (n, _char, string) {
		return _Utils_ap(
			string,
			A2(
				$elm$core$String$repeat,
				n - $elm$core$String$length(string),
				$elm$core$String$fromChar(_char)));
	});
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
var $terezka$intervals$Intervals$correctFloat = function (prec) {
	return A2(
		$elm$core$Basics$composeR,
		$myrho$elm_round$Round$round(prec),
		A2(
			$elm$core$Basics$composeR,
			$elm$core$String$toFloat,
			$elm$core$Maybe$withDefault(0)));
};
var $terezka$intervals$Intervals$getMultiples = F3(
	function (magnitude, allowDecimals, hasTickAmount) {
		var defaults = hasTickAmount ? _List_fromArray(
			[1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10]) : _List_fromArray(
			[1, 2, 2.5, 5, 10]);
		return allowDecimals ? defaults : ((magnitude === 1) ? A2(
			$elm$core$List$filter,
			function (n) {
				return _Utils_eq(
					$elm$core$Basics$round(n),
					n);
			},
			defaults) : ((magnitude <= 0.1) ? _List_fromArray(
			[1 / magnitude]) : defaults));
	});
var $terezka$intervals$Intervals$getPrecision = function (number) {
	var _v0 = A2(
		$elm$core$String$split,
		'e',
		$elm$core$String$fromFloat(number));
	if ((_v0.b && _v0.b.b) && (!_v0.b.b.b)) {
		var before = _v0.a;
		var _v1 = _v0.b;
		var after = _v1.a;
		return $elm$core$Basics$abs(
			A2(
				$elm$core$Maybe$withDefault,
				0,
				$elm$core$String$toInt(after)));
	} else {
		var _v2 = A2(
			$elm$core$String$split,
			'.',
			$elm$core$String$fromFloat(number));
		if ((_v2.b && _v2.b.b) && (!_v2.b.b.b)) {
			var before = _v2.a;
			var _v3 = _v2.b;
			var after = _v3.a;
			return $elm$core$String$length(after);
		} else {
			return 0;
		}
	}
};
var $elm$core$Basics$e = _Basics_e;
var $terezka$intervals$Intervals$toMagnitude = function (num) {
	return A2(
		$elm$core$Basics$pow,
		10,
		$elm$core$Basics$floor(
			A2($elm$core$Basics$logBase, $elm$core$Basics$e, num) / A2($elm$core$Basics$logBase, $elm$core$Basics$e, 10)));
};
var $terezka$intervals$Intervals$getInterval = F3(
	function (intervalRaw, allowDecimals, hasTickAmount) {
		var magnitude = $terezka$intervals$Intervals$toMagnitude(intervalRaw);
		var multiples = A3($terezka$intervals$Intervals$getMultiples, magnitude, allowDecimals, hasTickAmount);
		var normalized = intervalRaw / magnitude;
		var findMultipleExact = function (multiples_) {
			findMultipleExact:
			while (true) {
				if (multiples_.b) {
					var m1 = multiples_.a;
					var rest = multiples_.b;
					if (_Utils_cmp(m1 * magnitude, intervalRaw) > -1) {
						return m1;
					} else {
						var $temp$multiples_ = rest;
						multiples_ = $temp$multiples_;
						continue findMultipleExact;
					}
				} else {
					return 1;
				}
			}
		};
		var findMultiple = function (multiples_) {
			findMultiple:
			while (true) {
				if (multiples_.b) {
					if (multiples_.b.b) {
						var m1 = multiples_.a;
						var _v2 = multiples_.b;
						var m2 = _v2.a;
						var rest = _v2.b;
						if (_Utils_cmp(normalized, (m1 + m2) / 2) < 1) {
							return m1;
						} else {
							var $temp$multiples_ = A2($elm$core$List$cons, m2, rest);
							multiples_ = $temp$multiples_;
							continue findMultiple;
						}
					} else {
						var m1 = multiples_.a;
						var rest = multiples_.b;
						if (_Utils_cmp(normalized, m1) < 1) {
							return m1;
						} else {
							var $temp$multiples_ = rest;
							multiples_ = $temp$multiples_;
							continue findMultiple;
						}
					}
				} else {
					return 1;
				}
			}
		};
		var multiple = hasTickAmount ? findMultipleExact(multiples) : findMultiple(multiples);
		var precision = $terezka$intervals$Intervals$getPrecision(magnitude) + $terezka$intervals$Intervals$getPrecision(multiple);
		return A2($terezka$intervals$Intervals$correctFloat, precision, multiple * magnitude);
	});
var $terezka$intervals$Intervals$positions = F5(
	function (range, beginning, interval, m, acc) {
		positions:
		while (true) {
			var nextPosition = A2(
				$terezka$intervals$Intervals$correctFloat,
				$terezka$intervals$Intervals$getPrecision(interval),
				beginning + (m * interval));
			if (_Utils_cmp(nextPosition, range.ef) > 0) {
				return acc;
			} else {
				var $temp$range = range,
					$temp$beginning = beginning,
					$temp$interval = interval,
					$temp$m = m + 1,
					$temp$acc = _Utils_ap(
					acc,
					_List_fromArray(
						[nextPosition]));
				range = $temp$range;
				beginning = $temp$beginning;
				interval = $temp$interval;
				m = $temp$m;
				acc = $temp$acc;
				continue positions;
			}
		}
	});
var $terezka$intervals$Intervals$values = F4(
	function (allowDecimals, exact, amountRough, range) {
		var intervalRough = (range.ef - range.ac) / amountRough;
		var interval = A3($terezka$intervals$Intervals$getInterval, intervalRough, allowDecimals, exact);
		var intervalSafe = (!interval) ? 1 : interval;
		var beginning = A2($terezka$intervals$Intervals$getBeginning, range.ac, intervalSafe);
		var amountRoughSafe = (!amountRough) ? 1 : amountRough;
		return A5($terezka$intervals$Intervals$positions, range, beginning, intervalSafe, 0, _List_Nil);
	});
var $terezka$intervals$Intervals$floats = function (amount) {
	if (!amount.$) {
		var number = amount.a;
		return A3($terezka$intervals$Intervals$values, true, true, number);
	} else {
		var number = amount.a;
		return A3($terezka$intervals$Intervals$values, true, false, number);
	}
};
var $terezka$elm_charts$Internal$Svg$floats = F2(
	function (i, b) {
		return A2(
			$terezka$intervals$Intervals$floats,
			$terezka$intervals$Intervals$around(i),
			{ef: b.ef, ac: b.ac});
	});
var $terezka$elm_charts$Chart$Svg$floats = $terezka$elm_charts$Internal$Svg$floats;
var $ryan_haskell$date_format$DateFormat$Language$Language = F6(
	function (toMonthName, toMonthAbbreviation, toWeekdayName, toWeekdayAbbreviation, toAmPm, toOrdinalSuffix) {
		return {kn: toAmPm, kp: toMonthAbbreviation, kq: toMonthName, bi: toOrdinalSuffix, kr: toWeekdayAbbreviation, ks: toWeekdayName};
	});
var $ryan_haskell$date_format$DateFormat$Language$toEnglishAmPm = function (hour) {
	return (hour > 11) ? 'pm' : 'am';
};
var $ryan_haskell$date_format$DateFormat$Language$toEnglishMonthName = function (month) {
	switch (month) {
		case 0:
			return 'January';
		case 1:
			return 'February';
		case 2:
			return 'March';
		case 3:
			return 'April';
		case 4:
			return 'May';
		case 5:
			return 'June';
		case 6:
			return 'July';
		case 7:
			return 'August';
		case 8:
			return 'September';
		case 9:
			return 'October';
		case 10:
			return 'November';
		default:
			return 'December';
	}
};
var $ryan_haskell$date_format$DateFormat$Language$toEnglishSuffix = function (num) {
	var _v0 = A2($elm$core$Basics$modBy, 100, num);
	switch (_v0) {
		case 11:
			return 'th';
		case 12:
			return 'th';
		case 13:
			return 'th';
		default:
			var _v1 = A2($elm$core$Basics$modBy, 10, num);
			switch (_v1) {
				case 1:
					return 'st';
				case 2:
					return 'nd';
				case 3:
					return 'rd';
				default:
					return 'th';
			}
	}
};
var $ryan_haskell$date_format$DateFormat$Language$toEnglishWeekdayName = function (weekday) {
	switch (weekday) {
		case 0:
			return 'Monday';
		case 1:
			return 'Tuesday';
		case 2:
			return 'Wednesday';
		case 3:
			return 'Thursday';
		case 4:
			return 'Friday';
		case 5:
			return 'Saturday';
		default:
			return 'Sunday';
	}
};
var $ryan_haskell$date_format$DateFormat$Language$english = A6(
	$ryan_haskell$date_format$DateFormat$Language$Language,
	$ryan_haskell$date_format$DateFormat$Language$toEnglishMonthName,
	A2(
		$elm$core$Basics$composeR,
		$ryan_haskell$date_format$DateFormat$Language$toEnglishMonthName,
		$elm$core$String$left(3)),
	$ryan_haskell$date_format$DateFormat$Language$toEnglishWeekdayName,
	A2(
		$elm$core$Basics$composeR,
		$ryan_haskell$date_format$DateFormat$Language$toEnglishWeekdayName,
		$elm$core$String$left(3)),
	$ryan_haskell$date_format$DateFormat$Language$toEnglishAmPm,
	$ryan_haskell$date_format$DateFormat$Language$toEnglishSuffix);
var $elm$time$Time$flooredDiv = F2(
	function (numerator, denominator) {
		return $elm$core$Basics$floor(numerator / denominator);
	});
var $elm$time$Time$posixToMillis = function (_v0) {
	var millis = _v0;
	return millis;
};
var $elm$time$Time$toAdjustedMinutesHelp = F3(
	function (defaultOffset, posixMinutes, eras) {
		toAdjustedMinutesHelp:
		while (true) {
			if (!eras.b) {
				return posixMinutes + defaultOffset;
			} else {
				var era = eras.a;
				var olderEras = eras.b;
				if (_Utils_cmp(era.dc, posixMinutes) < 0) {
					return posixMinutes + era.c;
				} else {
					var $temp$defaultOffset = defaultOffset,
						$temp$posixMinutes = posixMinutes,
						$temp$eras = olderEras;
					defaultOffset = $temp$defaultOffset;
					posixMinutes = $temp$posixMinutes;
					eras = $temp$eras;
					continue toAdjustedMinutesHelp;
				}
			}
		}
	});
var $elm$time$Time$toAdjustedMinutes = F2(
	function (_v0, time) {
		var defaultOffset = _v0.a;
		var eras = _v0.b;
		return A3(
			$elm$time$Time$toAdjustedMinutesHelp,
			defaultOffset,
			A2(
				$elm$time$Time$flooredDiv,
				$elm$time$Time$posixToMillis(time),
				60000),
			eras);
	});
var $elm$time$Time$toHour = F2(
	function (zone, time) {
		return A2(
			$elm$core$Basics$modBy,
			24,
			A2(
				$elm$time$Time$flooredDiv,
				A2($elm$time$Time$toAdjustedMinutes, zone, time),
				60));
	});
var $ryan_haskell$date_format$DateFormat$amPm = F3(
	function (language, zone, posix) {
		return language.kn(
			A2($elm$time$Time$toHour, zone, posix));
	});
var $elm$time$Time$toCivil = function (minutes) {
	var rawDay = A2($elm$time$Time$flooredDiv, minutes, 60 * 24) + 719468;
	var era = (((rawDay >= 0) ? rawDay : (rawDay - 146096)) / 146097) | 0;
	var dayOfEra = rawDay - (era * 146097);
	var yearOfEra = ((((dayOfEra - ((dayOfEra / 1460) | 0)) + ((dayOfEra / 36524) | 0)) - ((dayOfEra / 146096) | 0)) / 365) | 0;
	var dayOfYear = dayOfEra - (((365 * yearOfEra) + ((yearOfEra / 4) | 0)) - ((yearOfEra / 100) | 0));
	var mp = (((5 * dayOfYear) + 2) / 153) | 0;
	var month = mp + ((mp < 10) ? 3 : (-9));
	var year = yearOfEra + (era * 400);
	return {
		dO: (dayOfYear - ((((153 * mp) + 2) / 5) | 0)) + 1,
		iw: month,
		e5: year + ((month <= 2) ? 1 : 0)
	};
};
var $elm$time$Time$toDay = F2(
	function (zone, time) {
		return $elm$time$Time$toCivil(
			A2($elm$time$Time$toAdjustedMinutes, zone, time)).dO;
	});
var $ryan_haskell$date_format$DateFormat$dayOfMonth = $elm$time$Time$toDay;
var $elm$time$Time$Sun = 6;
var $elm$time$Time$Fri = 4;
var $elm$time$Time$Mon = 0;
var $elm$time$Time$Sat = 5;
var $elm$time$Time$Thu = 3;
var $elm$time$Time$Tue = 1;
var $elm$time$Time$Wed = 2;
var $ryan_haskell$date_format$DateFormat$days = _List_fromArray(
	[6, 0, 1, 2, 3, 4, 5]);
var $elm$time$Time$toWeekday = F2(
	function (zone, time) {
		var _v0 = A2(
			$elm$core$Basics$modBy,
			7,
			A2(
				$elm$time$Time$flooredDiv,
				A2($elm$time$Time$toAdjustedMinutes, zone, time),
				60 * 24));
		switch (_v0) {
			case 0:
				return 3;
			case 1:
				return 4;
			case 2:
				return 5;
			case 3:
				return 6;
			case 4:
				return 0;
			case 5:
				return 1;
			default:
				return 2;
		}
	});
var $ryan_haskell$date_format$DateFormat$dayOfWeek = F2(
	function (zone, posix) {
		return function (_v1) {
			var i = _v1.a;
			return i;
		}(
			A2(
				$elm$core$Maybe$withDefault,
				_Utils_Tuple2(0, 6),
				$elm$core$List$head(
					A2(
						$elm$core$List$filter,
						function (_v0) {
							var day = _v0.b;
							return _Utils_eq(
								day,
								A2($elm$time$Time$toWeekday, zone, posix));
						},
						A2(
							$elm$core$List$indexedMap,
							F2(
								function (i, day) {
									return _Utils_Tuple2(i, day);
								}),
							$ryan_haskell$date_format$DateFormat$days)))));
	});
var $ryan_haskell$date_format$DateFormat$isLeapYear = function (year_) {
	return (!(!A2($elm$core$Basics$modBy, 4, year_))) ? false : ((!(!A2($elm$core$Basics$modBy, 100, year_))) ? true : ((!(!A2($elm$core$Basics$modBy, 400, year_))) ? false : true));
};
var $ryan_haskell$date_format$DateFormat$daysInMonth = F2(
	function (year_, month) {
		switch (month) {
			case 0:
				return 31;
			case 1:
				return $ryan_haskell$date_format$DateFormat$isLeapYear(year_) ? 29 : 28;
			case 2:
				return 31;
			case 3:
				return 30;
			case 4:
				return 31;
			case 5:
				return 30;
			case 6:
				return 31;
			case 7:
				return 31;
			case 8:
				return 30;
			case 9:
				return 31;
			case 10:
				return 30;
			default:
				return 31;
		}
	});
var $elm$time$Time$Jan = 0;
var $elm$time$Time$Apr = 3;
var $elm$time$Time$Aug = 7;
var $elm$time$Time$Dec = 11;
var $elm$time$Time$Feb = 1;
var $elm$time$Time$Jul = 6;
var $elm$time$Time$Jun = 5;
var $elm$time$Time$Mar = 2;
var $elm$time$Time$May = 4;
var $elm$time$Time$Nov = 10;
var $elm$time$Time$Oct = 9;
var $elm$time$Time$Sep = 8;
var $ryan_haskell$date_format$DateFormat$months = _List_fromArray(
	[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
var $elm$time$Time$toMonth = F2(
	function (zone, time) {
		var _v0 = $elm$time$Time$toCivil(
			A2($elm$time$Time$toAdjustedMinutes, zone, time)).iw;
		switch (_v0) {
			case 1:
				return 0;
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
			case 7:
				return 6;
			case 8:
				return 7;
			case 9:
				return 8;
			case 10:
				return 9;
			case 11:
				return 10;
			default:
				return 11;
		}
	});
var $ryan_haskell$date_format$DateFormat$monthPair = F2(
	function (zone, posix) {
		return A2(
			$elm$core$Maybe$withDefault,
			_Utils_Tuple2(0, 0),
			$elm$core$List$head(
				A2(
					$elm$core$List$filter,
					function (_v0) {
						var i = _v0.a;
						var m = _v0.b;
						return _Utils_eq(
							m,
							A2($elm$time$Time$toMonth, zone, posix));
					},
					A2(
						$elm$core$List$indexedMap,
						F2(
							function (a, b) {
								return _Utils_Tuple2(a, b);
							}),
						$ryan_haskell$date_format$DateFormat$months))));
	});
var $ryan_haskell$date_format$DateFormat$monthNumber_ = F2(
	function (zone, posix) {
		return 1 + function (_v0) {
			var i = _v0.a;
			var m = _v0.b;
			return i;
		}(
			A2($ryan_haskell$date_format$DateFormat$monthPair, zone, posix));
	});
var $elm$time$Time$toYear = F2(
	function (zone, time) {
		return $elm$time$Time$toCivil(
			A2($elm$time$Time$toAdjustedMinutes, zone, time)).e5;
	});
var $ryan_haskell$date_format$DateFormat$dayOfYear = F2(
	function (zone, posix) {
		var monthsBeforeThisOne = A2(
			$elm$core$List$take,
			A2($ryan_haskell$date_format$DateFormat$monthNumber_, zone, posix) - 1,
			$ryan_haskell$date_format$DateFormat$months);
		var daysBeforeThisMonth = $elm$core$List$sum(
			A2(
				$elm$core$List$map,
				$ryan_haskell$date_format$DateFormat$daysInMonth(
					A2($elm$time$Time$toYear, zone, posix)),
				monthsBeforeThisOne));
		return daysBeforeThisMonth + A2($ryan_haskell$date_format$DateFormat$dayOfMonth, zone, posix);
	});
var $ryan_haskell$date_format$DateFormat$quarter = F2(
	function (zone, posix) {
		return (A2($ryan_haskell$date_format$DateFormat$monthNumber_, zone, posix) / 4) | 0;
	});
var $elm$core$String$right = F2(
	function (n, string) {
		return (n < 1) ? '' : A3(
			$elm$core$String$slice,
			-n,
			$elm$core$String$length(string),
			string);
	});
var $ryan_haskell$date_format$DateFormat$toFixedLength = F2(
	function (totalChars, num) {
		var numStr = $elm$core$String$fromInt(num);
		var numZerosNeeded = totalChars - $elm$core$String$length(numStr);
		var zeros = A2(
			$elm$core$String$join,
			'',
			A2(
				$elm$core$List$map,
				function (_v0) {
					return '0';
				},
				A2($elm$core$List$range, 1, numZerosNeeded)));
		return _Utils_ap(zeros, numStr);
	});
var $elm$time$Time$toMillis = F2(
	function (_v0, time) {
		return A2(
			$elm$core$Basics$modBy,
			1000,
			$elm$time$Time$posixToMillis(time));
	});
var $elm$time$Time$toMinute = F2(
	function (zone, time) {
		return A2(
			$elm$core$Basics$modBy,
			60,
			A2($elm$time$Time$toAdjustedMinutes, zone, time));
	});
var $ryan_haskell$date_format$DateFormat$toNonMilitary = function (num) {
	return (!num) ? 12 : ((num <= 12) ? num : (num - 12));
};
var $elm$time$Time$toSecond = F2(
	function (_v0, time) {
		return A2(
			$elm$core$Basics$modBy,
			60,
			A2(
				$elm$time$Time$flooredDiv,
				$elm$time$Time$posixToMillis(time),
				1000));
	});
var $elm$core$String$toUpper = _String_toUpper;
var $elm$time$Time$Posix = $elm$core$Basics$identity;
var $elm$time$Time$millisToPosix = $elm$core$Basics$identity;
var $ryan_haskell$date_format$DateFormat$millisecondsPerYear = $elm$core$Basics$round((((1000 * 60) * 60) * 24) * 365.25);
var $ryan_haskell$date_format$DateFormat$firstDayOfYear = F2(
	function (zone, time) {
		return $elm$time$Time$millisToPosix(
			$ryan_haskell$date_format$DateFormat$millisecondsPerYear * A2($elm$time$Time$toYear, zone, time));
	});
var $ryan_haskell$date_format$DateFormat$weekOfYear = F2(
	function (zone, posix) {
		var firstDay = A2($ryan_haskell$date_format$DateFormat$firstDayOfYear, zone, posix);
		var firstDayOffset = A2($ryan_haskell$date_format$DateFormat$dayOfWeek, zone, firstDay);
		var daysSoFar = A2($ryan_haskell$date_format$DateFormat$dayOfYear, zone, posix);
		return (((daysSoFar + firstDayOffset) / 7) | 0) + 1;
	});
var $ryan_haskell$date_format$DateFormat$year = F2(
	function (zone, time) {
		return $elm$core$String$fromInt(
			A2($elm$time$Time$toYear, zone, time));
	});
var $ryan_haskell$date_format$DateFormat$piece = F4(
	function (language, zone, posix, token) {
		switch (token.$) {
			case 0:
				return $elm$core$String$fromInt(
					A2($ryan_haskell$date_format$DateFormat$monthNumber_, zone, posix));
			case 1:
				return function (num) {
					return _Utils_ap(
						$elm$core$String$fromInt(num),
						language.bi(num));
				}(
					A2($ryan_haskell$date_format$DateFormat$monthNumber_, zone, posix));
			case 2:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					2,
					A2($ryan_haskell$date_format$DateFormat$monthNumber_, zone, posix));
			case 3:
				return language.kp(
					A2($elm$time$Time$toMonth, zone, posix));
			case 4:
				return language.kq(
					A2($elm$time$Time$toMonth, zone, posix));
			case 17:
				return $elm$core$String$fromInt(
					1 + A2($ryan_haskell$date_format$DateFormat$quarter, zone, posix));
			case 18:
				return function (num) {
					return _Utils_ap(
						$elm$core$String$fromInt(num),
						language.bi(num));
				}(
					1 + A2($ryan_haskell$date_format$DateFormat$quarter, zone, posix));
			case 5:
				return $elm$core$String$fromInt(
					A2($ryan_haskell$date_format$DateFormat$dayOfMonth, zone, posix));
			case 6:
				return function (num) {
					return _Utils_ap(
						$elm$core$String$fromInt(num),
						language.bi(num));
				}(
					A2($ryan_haskell$date_format$DateFormat$dayOfMonth, zone, posix));
			case 7:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					2,
					A2($ryan_haskell$date_format$DateFormat$dayOfMonth, zone, posix));
			case 8:
				return $elm$core$String$fromInt(
					A2($ryan_haskell$date_format$DateFormat$dayOfYear, zone, posix));
			case 9:
				return function (num) {
					return _Utils_ap(
						$elm$core$String$fromInt(num),
						language.bi(num));
				}(
					A2($ryan_haskell$date_format$DateFormat$dayOfYear, zone, posix));
			case 10:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					3,
					A2($ryan_haskell$date_format$DateFormat$dayOfYear, zone, posix));
			case 11:
				return $elm$core$String$fromInt(
					A2($ryan_haskell$date_format$DateFormat$dayOfWeek, zone, posix));
			case 12:
				return function (num) {
					return _Utils_ap(
						$elm$core$String$fromInt(num),
						language.bi(num));
				}(
					A2($ryan_haskell$date_format$DateFormat$dayOfWeek, zone, posix));
			case 13:
				return language.kr(
					A2($elm$time$Time$toWeekday, zone, posix));
			case 14:
				return language.ks(
					A2($elm$time$Time$toWeekday, zone, posix));
			case 19:
				return $elm$core$String$fromInt(
					A2($ryan_haskell$date_format$DateFormat$weekOfYear, zone, posix));
			case 20:
				return function (num) {
					return _Utils_ap(
						$elm$core$String$fromInt(num),
						language.bi(num));
				}(
					A2($ryan_haskell$date_format$DateFormat$weekOfYear, zone, posix));
			case 21:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					2,
					A2($ryan_haskell$date_format$DateFormat$weekOfYear, zone, posix));
			case 15:
				return A2(
					$elm$core$String$right,
					2,
					A2($ryan_haskell$date_format$DateFormat$year, zone, posix));
			case 16:
				return A2($ryan_haskell$date_format$DateFormat$year, zone, posix);
			case 22:
				return $elm$core$String$toUpper(
					A3($ryan_haskell$date_format$DateFormat$amPm, language, zone, posix));
			case 23:
				return $elm$core$String$toLower(
					A3($ryan_haskell$date_format$DateFormat$amPm, language, zone, posix));
			case 24:
				return $elm$core$String$fromInt(
					A2($elm$time$Time$toHour, zone, posix));
			case 25:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					2,
					A2($elm$time$Time$toHour, zone, posix));
			case 26:
				return $elm$core$String$fromInt(
					$ryan_haskell$date_format$DateFormat$toNonMilitary(
						A2($elm$time$Time$toHour, zone, posix)));
			case 27:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					2,
					$ryan_haskell$date_format$DateFormat$toNonMilitary(
						A2($elm$time$Time$toHour, zone, posix)));
			case 28:
				return $elm$core$String$fromInt(
					1 + A2($elm$time$Time$toHour, zone, posix));
			case 29:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					2,
					1 + A2($elm$time$Time$toHour, zone, posix));
			case 30:
				return $elm$core$String$fromInt(
					A2($elm$time$Time$toMinute, zone, posix));
			case 31:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					2,
					A2($elm$time$Time$toMinute, zone, posix));
			case 32:
				return $elm$core$String$fromInt(
					A2($elm$time$Time$toSecond, zone, posix));
			case 33:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					2,
					A2($elm$time$Time$toSecond, zone, posix));
			case 34:
				return $elm$core$String$fromInt(
					A2($elm$time$Time$toMillis, zone, posix));
			case 35:
				return A2(
					$ryan_haskell$date_format$DateFormat$toFixedLength,
					3,
					A2($elm$time$Time$toMillis, zone, posix));
			default:
				var string = token.a;
				return string;
		}
	});
var $ryan_haskell$date_format$DateFormat$formatWithLanguage = F4(
	function (language, tokens, zone, time) {
		return A2(
			$elm$core$String$join,
			'',
			A2(
				$elm$core$List$map,
				A3($ryan_haskell$date_format$DateFormat$piece, language, zone, time),
				tokens));
	});
var $ryan_haskell$date_format$DateFormat$format = $ryan_haskell$date_format$DateFormat$formatWithLanguage($ryan_haskell$date_format$DateFormat$Language$english);
var $ryan_haskell$date_format$DateFormat$HourMilitaryFixed = {$: 25};
var $ryan_haskell$date_format$DateFormat$hourMilitaryFixed = $ryan_haskell$date_format$DateFormat$HourMilitaryFixed;
var $ryan_haskell$date_format$DateFormat$MinuteFixed = {$: 31};
var $ryan_haskell$date_format$DateFormat$minuteFixed = $ryan_haskell$date_format$DateFormat$MinuteFixed;
var $ryan_haskell$date_format$DateFormat$Text = function (a) {
	return {$: 36, a: a};
};
var $ryan_haskell$date_format$DateFormat$text = $ryan_haskell$date_format$DateFormat$Text;
var $terezka$elm_charts$Internal$Svg$formatClock = $ryan_haskell$date_format$DateFormat$format(
	_List_fromArray(
		[
			$ryan_haskell$date_format$DateFormat$hourMilitaryFixed,
			$ryan_haskell$date_format$DateFormat$text(':'),
			$ryan_haskell$date_format$DateFormat$minuteFixed
		]));
var $ryan_haskell$date_format$DateFormat$MillisecondFixed = {$: 35};
var $ryan_haskell$date_format$DateFormat$millisecondFixed = $ryan_haskell$date_format$DateFormat$MillisecondFixed;
var $ryan_haskell$date_format$DateFormat$SecondFixed = {$: 33};
var $ryan_haskell$date_format$DateFormat$secondFixed = $ryan_haskell$date_format$DateFormat$SecondFixed;
var $terezka$elm_charts$Internal$Svg$formatClockMillis = $ryan_haskell$date_format$DateFormat$format(
	_List_fromArray(
		[
			$ryan_haskell$date_format$DateFormat$hourMilitaryFixed,
			$ryan_haskell$date_format$DateFormat$text(':'),
			$ryan_haskell$date_format$DateFormat$minuteFixed,
			$ryan_haskell$date_format$DateFormat$text(':'),
			$ryan_haskell$date_format$DateFormat$secondFixed,
			$ryan_haskell$date_format$DateFormat$text(':'),
			$ryan_haskell$date_format$DateFormat$millisecondFixed
		]));
var $terezka$elm_charts$Internal$Svg$formatClockSecond = $ryan_haskell$date_format$DateFormat$format(
	_List_fromArray(
		[
			$ryan_haskell$date_format$DateFormat$hourMilitaryFixed,
			$ryan_haskell$date_format$DateFormat$text(':'),
			$ryan_haskell$date_format$DateFormat$minuteFixed,
			$ryan_haskell$date_format$DateFormat$text(':'),
			$ryan_haskell$date_format$DateFormat$secondFixed
		]));
var $ryan_haskell$date_format$DateFormat$DayOfMonthNumber = {$: 5};
var $ryan_haskell$date_format$DateFormat$dayOfMonthNumber = $ryan_haskell$date_format$DateFormat$DayOfMonthNumber;
var $ryan_haskell$date_format$DateFormat$MonthNumber = {$: 0};
var $ryan_haskell$date_format$DateFormat$monthNumber = $ryan_haskell$date_format$DateFormat$MonthNumber;
var $terezka$elm_charts$Internal$Svg$formatDate = $ryan_haskell$date_format$DateFormat$format(
	_List_fromArray(
		[
			$ryan_haskell$date_format$DateFormat$monthNumber,
			$ryan_haskell$date_format$DateFormat$text('/'),
			$ryan_haskell$date_format$DateFormat$dayOfMonthNumber
		]));
var $ryan_haskell$date_format$DateFormat$MonthNameAbbreviated = {$: 3};
var $ryan_haskell$date_format$DateFormat$monthNameAbbreviated = $ryan_haskell$date_format$DateFormat$MonthNameAbbreviated;
var $terezka$elm_charts$Internal$Svg$formatMonth = $ryan_haskell$date_format$DateFormat$format(
	_List_fromArray(
		[$ryan_haskell$date_format$DateFormat$monthNameAbbreviated]));
var $ryan_haskell$date_format$DateFormat$DayOfWeekNameFull = {$: 14};
var $ryan_haskell$date_format$DateFormat$dayOfWeekNameFull = $ryan_haskell$date_format$DateFormat$DayOfWeekNameFull;
var $terezka$elm_charts$Internal$Svg$formatWeekday = $ryan_haskell$date_format$DateFormat$format(
	_List_fromArray(
		[$ryan_haskell$date_format$DateFormat$dayOfWeekNameFull]));
var $ryan_haskell$date_format$DateFormat$YearNumber = {$: 16};
var $ryan_haskell$date_format$DateFormat$yearNumber = $ryan_haskell$date_format$DateFormat$YearNumber;
var $terezka$elm_charts$Internal$Svg$formatYear = $ryan_haskell$date_format$DateFormat$format(
	_List_fromArray(
		[$ryan_haskell$date_format$DateFormat$yearNumber]));
var $terezka$elm_charts$Internal$Svg$formatTime = F2(
	function (zone, time) {
		var _v0 = A2($elm$core$Maybe$withDefault, time.kD, time.fz);
		switch (_v0) {
			case 0:
				return A2($terezka$elm_charts$Internal$Svg$formatClockMillis, zone, time.km);
			case 1:
				return A2($terezka$elm_charts$Internal$Svg$formatClockSecond, zone, time.km);
			case 2:
				return A2($terezka$elm_charts$Internal$Svg$formatClock, zone, time.km);
			case 3:
				return A2($terezka$elm_charts$Internal$Svg$formatClock, zone, time.km);
			case 4:
				return (time.iU === 7) ? A2($terezka$elm_charts$Internal$Svg$formatWeekday, zone, time.km) : A2($terezka$elm_charts$Internal$Svg$formatDate, zone, time.km);
			case 5:
				return A2($terezka$elm_charts$Internal$Svg$formatMonth, zone, time.km);
			default:
				return A2($terezka$elm_charts$Internal$Svg$formatYear, zone, time.km);
		}
	});
var $terezka$elm_charts$Chart$Svg$formatTime = $terezka$elm_charts$Internal$Svg$formatTime;
var $terezka$elm_charts$Internal$Svg$generate = F3(
	function (amount, _v0, limits) {
		var func = _v0;
		return A2(func, amount, limits);
	});
var $terezka$elm_charts$Chart$Svg$generate = $terezka$elm_charts$Internal$Svg$generate;
var $terezka$intervals$Intervals$ints = F2(
	function (amount, range) {
		return A2(
			$elm$core$List$map,
			$elm$core$Basics$round,
			function () {
				if (!amount.$) {
					var number = amount.a;
					return A4($terezka$intervals$Intervals$values, false, true, number, range);
				} else {
					var number = amount.a;
					return A4($terezka$intervals$Intervals$values, false, false, number, range);
				}
			}());
	});
var $terezka$elm_charts$Internal$Svg$ints = F2(
	function (i, b) {
		return A2(
			$terezka$intervals$Intervals$ints,
			$terezka$intervals$Intervals$around(i),
			{ef: b.ef, ac: b.ac});
	});
var $terezka$elm_charts$Chart$Svg$ints = $terezka$elm_charts$Internal$Svg$ints;
var $terezka$intervals$Intervals$Day = 4;
var $terezka$intervals$Intervals$Hour = 3;
var $terezka$intervals$Intervals$Millisecond = 0;
var $terezka$intervals$Intervals$Minute = 2;
var $terezka$intervals$Intervals$Month = 5;
var $terezka$intervals$Intervals$Second = 1;
var $terezka$intervals$Intervals$Year = 6;
var $justinmimbs$time_extra$Time$Extra$Day = 11;
var $justinmimbs$date$Date$Days = 3;
var $justinmimbs$time_extra$Time$Extra$Millisecond = 15;
var $justinmimbs$time_extra$Time$Extra$Month = 2;
var $justinmimbs$date$Date$Months = 1;
var $justinmimbs$date$Date$RD = $elm$core$Basics$identity;
var $justinmimbs$date$Date$isLeapYear = function (y) {
	return ((!A2($elm$core$Basics$modBy, 4, y)) && (!(!A2($elm$core$Basics$modBy, 100, y)))) || (!A2($elm$core$Basics$modBy, 400, y));
};
var $justinmimbs$date$Date$daysBeforeMonth = F2(
	function (y, m) {
		var leapDays = $justinmimbs$date$Date$isLeapYear(y) ? 1 : 0;
		switch (m) {
			case 0:
				return 0;
			case 1:
				return 31;
			case 2:
				return 59 + leapDays;
			case 3:
				return 90 + leapDays;
			case 4:
				return 120 + leapDays;
			case 5:
				return 151 + leapDays;
			case 6:
				return 181 + leapDays;
			case 7:
				return 212 + leapDays;
			case 8:
				return 243 + leapDays;
			case 9:
				return 273 + leapDays;
			case 10:
				return 304 + leapDays;
			default:
				return 334 + leapDays;
		}
	});
var $justinmimbs$date$Date$floorDiv = F2(
	function (a, b) {
		return $elm$core$Basics$floor(a / b);
	});
var $justinmimbs$date$Date$daysBeforeYear = function (y1) {
	var y = y1 - 1;
	var leapYears = (A2($justinmimbs$date$Date$floorDiv, y, 4) - A2($justinmimbs$date$Date$floorDiv, y, 100)) + A2($justinmimbs$date$Date$floorDiv, y, 400);
	return (365 * y) + leapYears;
};
var $justinmimbs$date$Date$daysInMonth = F2(
	function (y, m) {
		switch (m) {
			case 0:
				return 31;
			case 1:
				return $justinmimbs$date$Date$isLeapYear(y) ? 29 : 28;
			case 2:
				return 31;
			case 3:
				return 30;
			case 4:
				return 31;
			case 5:
				return 30;
			case 6:
				return 31;
			case 7:
				return 31;
			case 8:
				return 30;
			case 9:
				return 31;
			case 10:
				return 30;
			default:
				return 31;
		}
	});
var $justinmimbs$date$Date$monthToNumber = function (m) {
	switch (m) {
		case 0:
			return 1;
		case 1:
			return 2;
		case 2:
			return 3;
		case 3:
			return 4;
		case 4:
			return 5;
		case 5:
			return 6;
		case 6:
			return 7;
		case 7:
			return 8;
		case 8:
			return 9;
		case 9:
			return 10;
		case 10:
			return 11;
		default:
			return 12;
	}
};
var $justinmimbs$date$Date$numberToMonth = function (mn) {
	var _v0 = A2($elm$core$Basics$max, 1, mn);
	switch (_v0) {
		case 1:
			return 0;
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
		case 7:
			return 6;
		case 8:
			return 7;
		case 9:
			return 8;
		case 10:
			return 9;
		case 11:
			return 10;
		default:
			return 11;
	}
};
var $justinmimbs$date$Date$toCalendarDateHelp = F3(
	function (y, m, d) {
		toCalendarDateHelp:
		while (true) {
			var monthDays = A2($justinmimbs$date$Date$daysInMonth, y, m);
			var mn = $justinmimbs$date$Date$monthToNumber(m);
			if ((mn < 12) && (_Utils_cmp(d, monthDays) > 0)) {
				var $temp$y = y,
					$temp$m = $justinmimbs$date$Date$numberToMonth(mn + 1),
					$temp$d = d - monthDays;
				y = $temp$y;
				m = $temp$m;
				d = $temp$d;
				continue toCalendarDateHelp;
			} else {
				return {dO: d, iw: m, e5: y};
			}
		}
	});
var $justinmimbs$date$Date$divWithRemainder = F2(
	function (a, b) {
		return _Utils_Tuple2(
			A2($justinmimbs$date$Date$floorDiv, a, b),
			A2($elm$core$Basics$modBy, b, a));
	});
var $justinmimbs$date$Date$year = function (_v0) {
	var rd = _v0;
	var _v1 = A2($justinmimbs$date$Date$divWithRemainder, rd, 146097);
	var n400 = _v1.a;
	var r400 = _v1.b;
	var _v2 = A2($justinmimbs$date$Date$divWithRemainder, r400, 36524);
	var n100 = _v2.a;
	var r100 = _v2.b;
	var _v3 = A2($justinmimbs$date$Date$divWithRemainder, r100, 1461);
	var n4 = _v3.a;
	var r4 = _v3.b;
	var _v4 = A2($justinmimbs$date$Date$divWithRemainder, r4, 365);
	var n1 = _v4.a;
	var r1 = _v4.b;
	var n = (!r1) ? 0 : 1;
	return ((((n400 * 400) + (n100 * 100)) + (n4 * 4)) + n1) + n;
};
var $justinmimbs$date$Date$toOrdinalDate = function (_v0) {
	var rd = _v0;
	var y = $justinmimbs$date$Date$year(rd);
	return {
		cP: rd - $justinmimbs$date$Date$daysBeforeYear(y),
		e5: y
	};
};
var $justinmimbs$date$Date$toCalendarDate = function (_v0) {
	var rd = _v0;
	var date = $justinmimbs$date$Date$toOrdinalDate(rd);
	return A3($justinmimbs$date$Date$toCalendarDateHelp, date.e5, 0, date.cP);
};
var $justinmimbs$date$Date$add = F3(
	function (unit, n, _v0) {
		var rd = _v0;
		switch (unit) {
			case 0:
				return A3($justinmimbs$date$Date$add, 1, 12 * n, rd);
			case 1:
				var date = $justinmimbs$date$Date$toCalendarDate(rd);
				var wholeMonths = ((12 * (date.e5 - 1)) + ($justinmimbs$date$Date$monthToNumber(date.iw) - 1)) + n;
				var m = $justinmimbs$date$Date$numberToMonth(
					A2($elm$core$Basics$modBy, 12, wholeMonths) + 1);
				var y = A2($justinmimbs$date$Date$floorDiv, wholeMonths, 12) + 1;
				return ($justinmimbs$date$Date$daysBeforeYear(y) + A2($justinmimbs$date$Date$daysBeforeMonth, y, m)) + A2(
					$elm$core$Basics$min,
					date.dO,
					A2($justinmimbs$date$Date$daysInMonth, y, m));
			case 2:
				return rd + (7 * n);
			default:
				return rd + n;
		}
	});
var $justinmimbs$date$Date$fromCalendarDate = F3(
	function (y, m, d) {
		return ($justinmimbs$date$Date$daysBeforeYear(y) + A2($justinmimbs$date$Date$daysBeforeMonth, y, m)) + A3(
			$elm$core$Basics$clamp,
			1,
			A2($justinmimbs$date$Date$daysInMonth, y, m),
			d);
	});
var $justinmimbs$date$Date$fromPosix = F2(
	function (zone, posix) {
		return A3(
			$justinmimbs$date$Date$fromCalendarDate,
			A2($elm$time$Time$toYear, zone, posix),
			A2($elm$time$Time$toMonth, zone, posix),
			A2($elm$time$Time$toDay, zone, posix));
	});
var $justinmimbs$date$Date$toRataDie = function (_v0) {
	var rd = _v0;
	return rd;
};
var $justinmimbs$time_extra$Time$Extra$dateToMillis = function (date) {
	var daysSinceEpoch = $justinmimbs$date$Date$toRataDie(date) - 719163;
	return daysSinceEpoch * 86400000;
};
var $justinmimbs$time_extra$Time$Extra$timeFromClock = F4(
	function (hour, minute, second, millisecond) {
		return (((hour * 3600000) + (minute * 60000)) + (second * 1000)) + millisecond;
	});
var $justinmimbs$time_extra$Time$Extra$timeFromPosix = F2(
	function (zone, posix) {
		return A4(
			$justinmimbs$time_extra$Time$Extra$timeFromClock,
			A2($elm$time$Time$toHour, zone, posix),
			A2($elm$time$Time$toMinute, zone, posix),
			A2($elm$time$Time$toSecond, zone, posix),
			A2($elm$time$Time$toMillis, zone, posix));
	});
var $justinmimbs$time_extra$Time$Extra$toOffset = F2(
	function (zone, posix) {
		var millis = $elm$time$Time$posixToMillis(posix);
		var localMillis = $justinmimbs$time_extra$Time$Extra$dateToMillis(
			A2($justinmimbs$date$Date$fromPosix, zone, posix)) + A2($justinmimbs$time_extra$Time$Extra$timeFromPosix, zone, posix);
		return ((localMillis - millis) / 60000) | 0;
	});
var $justinmimbs$time_extra$Time$Extra$posixFromDateTime = F3(
	function (zone, date, time) {
		var millis = $justinmimbs$time_extra$Time$Extra$dateToMillis(date) + time;
		var offset0 = A2(
			$justinmimbs$time_extra$Time$Extra$toOffset,
			zone,
			$elm$time$Time$millisToPosix(millis));
		var posix1 = $elm$time$Time$millisToPosix(millis - (offset0 * 60000));
		var offset1 = A2($justinmimbs$time_extra$Time$Extra$toOffset, zone, posix1);
		if (_Utils_eq(offset0, offset1)) {
			return posix1;
		} else {
			var posix2 = $elm$time$Time$millisToPosix(millis - (offset1 * 60000));
			var offset2 = A2($justinmimbs$time_extra$Time$Extra$toOffset, zone, posix2);
			return _Utils_eq(offset1, offset2) ? posix2 : posix1;
		}
	});
var $justinmimbs$time_extra$Time$Extra$add = F4(
	function (interval, n, zone, posix) {
		add:
		while (true) {
			switch (interval) {
				case 15:
					return $elm$time$Time$millisToPosix(
						$elm$time$Time$posixToMillis(posix) + n);
				case 14:
					var $temp$interval = 15,
						$temp$n = n * 1000,
						$temp$zone = zone,
						$temp$posix = posix;
					interval = $temp$interval;
					n = $temp$n;
					zone = $temp$zone;
					posix = $temp$posix;
					continue add;
				case 13:
					var $temp$interval = 15,
						$temp$n = n * 60000,
						$temp$zone = zone,
						$temp$posix = posix;
					interval = $temp$interval;
					n = $temp$n;
					zone = $temp$zone;
					posix = $temp$posix;
					continue add;
				case 12:
					var $temp$interval = 15,
						$temp$n = n * 3600000,
						$temp$zone = zone,
						$temp$posix = posix;
					interval = $temp$interval;
					n = $temp$n;
					zone = $temp$zone;
					posix = $temp$posix;
					continue add;
				case 11:
					return A3(
						$justinmimbs$time_extra$Time$Extra$posixFromDateTime,
						zone,
						A3(
							$justinmimbs$date$Date$add,
							3,
							n,
							A2($justinmimbs$date$Date$fromPosix, zone, posix)),
						A2($justinmimbs$time_extra$Time$Extra$timeFromPosix, zone, posix));
				case 2:
					return A3(
						$justinmimbs$time_extra$Time$Extra$posixFromDateTime,
						zone,
						A3(
							$justinmimbs$date$Date$add,
							1,
							n,
							A2($justinmimbs$date$Date$fromPosix, zone, posix)),
						A2($justinmimbs$time_extra$Time$Extra$timeFromPosix, zone, posix));
				case 0:
					var $temp$interval = 2,
						$temp$n = n * 12,
						$temp$zone = zone,
						$temp$posix = posix;
					interval = $temp$interval;
					n = $temp$n;
					zone = $temp$zone;
					posix = $temp$posix;
					continue add;
				case 1:
					var $temp$interval = 2,
						$temp$n = n * 3,
						$temp$zone = zone,
						$temp$posix = posix;
					interval = $temp$interval;
					n = $temp$n;
					zone = $temp$zone;
					posix = $temp$posix;
					continue add;
				case 3:
					var $temp$interval = 11,
						$temp$n = n * 7,
						$temp$zone = zone,
						$temp$posix = posix;
					interval = $temp$interval;
					n = $temp$n;
					zone = $temp$zone;
					posix = $temp$posix;
					continue add;
				default:
					var weekday = interval;
					var $temp$interval = 11,
						$temp$n = n * 7,
						$temp$zone = zone,
						$temp$posix = posix;
					interval = $temp$interval;
					n = $temp$n;
					zone = $temp$zone;
					posix = $temp$posix;
					continue add;
			}
		}
	});
var $justinmimbs$time_extra$Time$Extra$Week = 3;
var $justinmimbs$date$Date$Day = 11;
var $justinmimbs$date$Date$Friday = 8;
var $justinmimbs$date$Date$Monday = 4;
var $justinmimbs$date$Date$Month = 2;
var $justinmimbs$date$Date$Quarter = 1;
var $justinmimbs$date$Date$Saturday = 9;
var $justinmimbs$date$Date$Sunday = 10;
var $justinmimbs$date$Date$Thursday = 7;
var $justinmimbs$date$Date$Tuesday = 5;
var $justinmimbs$date$Date$Wednesday = 6;
var $justinmimbs$date$Date$Week = 3;
var $justinmimbs$date$Date$Year = 0;
var $justinmimbs$date$Date$weekdayNumber = function (_v0) {
	var rd = _v0;
	var _v1 = A2($elm$core$Basics$modBy, 7, rd);
	if (!_v1) {
		return 7;
	} else {
		var n = _v1;
		return n;
	}
};
var $justinmimbs$date$Date$weekdayToNumber = function (wd) {
	switch (wd) {
		case 0:
			return 1;
		case 1:
			return 2;
		case 2:
			return 3;
		case 3:
			return 4;
		case 4:
			return 5;
		case 5:
			return 6;
		default:
			return 7;
	}
};
var $justinmimbs$date$Date$daysSincePreviousWeekday = F2(
	function (wd, date) {
		return A2(
			$elm$core$Basics$modBy,
			7,
			($justinmimbs$date$Date$weekdayNumber(date) + 7) - $justinmimbs$date$Date$weekdayToNumber(wd));
	});
var $justinmimbs$date$Date$firstOfMonth = F2(
	function (y, m) {
		return ($justinmimbs$date$Date$daysBeforeYear(y) + A2($justinmimbs$date$Date$daysBeforeMonth, y, m)) + 1;
	});
var $justinmimbs$date$Date$firstOfYear = function (y) {
	return $justinmimbs$date$Date$daysBeforeYear(y) + 1;
};
var $justinmimbs$date$Date$month = A2(
	$elm$core$Basics$composeR,
	$justinmimbs$date$Date$toCalendarDate,
	function ($) {
		return $.iw;
	});
var $justinmimbs$date$Date$monthToQuarter = function (m) {
	return (($justinmimbs$date$Date$monthToNumber(m) + 2) / 3) | 0;
};
var $justinmimbs$date$Date$quarter = A2($elm$core$Basics$composeR, $justinmimbs$date$Date$month, $justinmimbs$date$Date$monthToQuarter);
var $justinmimbs$date$Date$quarterToMonth = function (q) {
	return $justinmimbs$date$Date$numberToMonth((q * 3) - 2);
};
var $justinmimbs$date$Date$floor = F2(
	function (interval, date) {
		var rd = date;
		switch (interval) {
			case 0:
				return $justinmimbs$date$Date$firstOfYear(
					$justinmimbs$date$Date$year(date));
			case 1:
				return A2(
					$justinmimbs$date$Date$firstOfMonth,
					$justinmimbs$date$Date$year(date),
					$justinmimbs$date$Date$quarterToMonth(
						$justinmimbs$date$Date$quarter(date)));
			case 2:
				return A2(
					$justinmimbs$date$Date$firstOfMonth,
					$justinmimbs$date$Date$year(date),
					$justinmimbs$date$Date$month(date));
			case 3:
				return rd - A2($justinmimbs$date$Date$daysSincePreviousWeekday, 0, date);
			case 4:
				return rd - A2($justinmimbs$date$Date$daysSincePreviousWeekday, 0, date);
			case 5:
				return rd - A2($justinmimbs$date$Date$daysSincePreviousWeekday, 1, date);
			case 6:
				return rd - A2($justinmimbs$date$Date$daysSincePreviousWeekday, 2, date);
			case 7:
				return rd - A2($justinmimbs$date$Date$daysSincePreviousWeekday, 3, date);
			case 8:
				return rd - A2($justinmimbs$date$Date$daysSincePreviousWeekday, 4, date);
			case 9:
				return rd - A2($justinmimbs$date$Date$daysSincePreviousWeekday, 5, date);
			case 10:
				return rd - A2($justinmimbs$date$Date$daysSincePreviousWeekday, 6, date);
			default:
				return date;
		}
	});
var $justinmimbs$time_extra$Time$Extra$floorDate = F3(
	function (dateInterval, zone, posix) {
		return A3(
			$justinmimbs$time_extra$Time$Extra$posixFromDateTime,
			zone,
			A2(
				$justinmimbs$date$Date$floor,
				dateInterval,
				A2($justinmimbs$date$Date$fromPosix, zone, posix)),
			0);
	});
var $justinmimbs$time_extra$Time$Extra$floor = F3(
	function (interval, zone, posix) {
		switch (interval) {
			case 15:
				return posix;
			case 14:
				return A3(
					$justinmimbs$time_extra$Time$Extra$posixFromDateTime,
					zone,
					A2($justinmimbs$date$Date$fromPosix, zone, posix),
					A4(
						$justinmimbs$time_extra$Time$Extra$timeFromClock,
						A2($elm$time$Time$toHour, zone, posix),
						A2($elm$time$Time$toMinute, zone, posix),
						A2($elm$time$Time$toSecond, zone, posix),
						0));
			case 13:
				return A3(
					$justinmimbs$time_extra$Time$Extra$posixFromDateTime,
					zone,
					A2($justinmimbs$date$Date$fromPosix, zone, posix),
					A4(
						$justinmimbs$time_extra$Time$Extra$timeFromClock,
						A2($elm$time$Time$toHour, zone, posix),
						A2($elm$time$Time$toMinute, zone, posix),
						0,
						0));
			case 12:
				return A3(
					$justinmimbs$time_extra$Time$Extra$posixFromDateTime,
					zone,
					A2($justinmimbs$date$Date$fromPosix, zone, posix),
					A4(
						$justinmimbs$time_extra$Time$Extra$timeFromClock,
						A2($elm$time$Time$toHour, zone, posix),
						0,
						0,
						0));
			case 11:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 11, zone, posix);
			case 2:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 2, zone, posix);
			case 0:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 0, zone, posix);
			case 1:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 1, zone, posix);
			case 3:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 3, zone, posix);
			case 4:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 4, zone, posix);
			case 5:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 5, zone, posix);
			case 6:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 6, zone, posix);
			case 7:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 7, zone, posix);
			case 8:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 8, zone, posix);
			case 9:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 9, zone, posix);
			default:
				return A3($justinmimbs$time_extra$Time$Extra$floorDate, 10, zone, posix);
		}
	});
var $justinmimbs$time_extra$Time$Extra$ceiling = F3(
	function (interval, zone, posix) {
		var floored = A3($justinmimbs$time_extra$Time$Extra$floor, interval, zone, posix);
		return _Utils_eq(floored, posix) ? posix : A4($justinmimbs$time_extra$Time$Extra$add, interval, 1, zone, floored);
	});
var $terezka$intervals$Intervals$Time$ceilingDay = F3(
	function (zone, mult, stamp) {
		return (mult === 7) ? A3($justinmimbs$time_extra$Time$Extra$ceiling, 3, zone, stamp) : A3($justinmimbs$time_extra$Time$Extra$ceiling, 11, zone, stamp);
	});
var $justinmimbs$time_extra$Time$Extra$Hour = 12;
var $justinmimbs$time_extra$Time$Extra$partsToPosix = F2(
	function (zone, _v0) {
		var year = _v0.e5;
		var month = _v0.iw;
		var day = _v0.dO;
		var hour = _v0.ct;
		var minute = _v0.cH;
		var second = _v0.c3;
		var millisecond = _v0.cG;
		return A3(
			$justinmimbs$time_extra$Time$Extra$posixFromDateTime,
			zone,
			A3($justinmimbs$date$Date$fromCalendarDate, year, month, day),
			A4(
				$justinmimbs$time_extra$Time$Extra$timeFromClock,
				A3($elm$core$Basics$clamp, 0, 23, hour),
				A3($elm$core$Basics$clamp, 0, 59, minute),
				A3($elm$core$Basics$clamp, 0, 59, second),
				A3($elm$core$Basics$clamp, 0, 999, millisecond)));
	});
var $justinmimbs$time_extra$Time$Extra$posixToParts = F2(
	function (zone, posix) {
		return {
			dO: A2($elm$time$Time$toDay, zone, posix),
			ct: A2($elm$time$Time$toHour, zone, posix),
			cG: A2($elm$time$Time$toMillis, zone, posix),
			cH: A2($elm$time$Time$toMinute, zone, posix),
			iw: A2($elm$time$Time$toMonth, zone, posix),
			c3: A2($elm$time$Time$toSecond, zone, posix),
			e5: A2($elm$time$Time$toYear, zone, posix)
		};
	});
var $terezka$intervals$Intervals$Time$ceilingHour = F3(
	function (zone, mult, stamp) {
		var parts = A2(
			$justinmimbs$time_extra$Time$Extra$posixToParts,
			zone,
			A3($justinmimbs$time_extra$Time$Extra$ceiling, 12, zone, stamp));
		var rem = parts.ct % mult;
		var _new = A2($justinmimbs$time_extra$Time$Extra$partsToPosix, zone, parts);
		return (!rem) ? _new : A4($justinmimbs$time_extra$Time$Extra$add, 12, mult - rem, zone, _new);
	});
var $justinmimbs$time_extra$Time$Extra$Minute = 13;
var $terezka$intervals$Intervals$Time$ceilingMinute = F3(
	function (zone, mult, stamp) {
		var parts = A2(
			$justinmimbs$time_extra$Time$Extra$posixToParts,
			zone,
			A3($justinmimbs$time_extra$Time$Extra$ceiling, 13, zone, stamp));
		var rem = parts.cH % mult;
		var _new = A2($justinmimbs$time_extra$Time$Extra$partsToPosix, zone, parts);
		return (!rem) ? _new : A4($justinmimbs$time_extra$Time$Extra$add, 13, mult - rem, zone, _new);
	});
var $terezka$intervals$Intervals$Time$intAsMonth = function (_int) {
	switch (_int) {
		case 1:
			return 0;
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
		case 7:
			return 6;
		case 8:
			return 7;
		case 9:
			return 8;
		case 10:
			return 9;
		case 11:
			return 10;
		case 12:
			return 11;
		default:
			return 11;
	}
};
var $terezka$intervals$Intervals$Time$monthAsInt = function (month) {
	switch (month) {
		case 0:
			return 1;
		case 1:
			return 2;
		case 2:
			return 3;
		case 3:
			return 4;
		case 4:
			return 5;
		case 5:
			return 6;
		case 6:
			return 7;
		case 7:
			return 8;
		case 8:
			return 9;
		case 9:
			return 10;
		case 10:
			return 11;
		default:
			return 12;
	}
};
var $terezka$intervals$Intervals$Time$ceilingMonth = F3(
	function (zone, mult, stamp) {
		var parts = A2(
			$justinmimbs$time_extra$Time$Extra$posixToParts,
			zone,
			A3($justinmimbs$time_extra$Time$Extra$ceiling, 2, zone, stamp));
		var monthInt = $terezka$intervals$Intervals$Time$monthAsInt(parts.iw);
		var rem = (monthInt - 1) % mult;
		var newMonth = (!rem) ? monthInt : ((monthInt - rem) + mult);
		return A2(
			$justinmimbs$time_extra$Time$Extra$partsToPosix,
			zone,
			(newMonth > 12) ? _Utils_update(
				parts,
				{
					iw: $terezka$intervals$Intervals$Time$intAsMonth(newMonth - 12),
					e5: parts.e5 + 1
				}) : _Utils_update(
				parts,
				{
					iw: $terezka$intervals$Intervals$Time$intAsMonth(newMonth)
				}));
	});
var $terezka$intervals$Intervals$Time$ceilingMs = F3(
	function (zone, mult, stamp) {
		var parts = A2($justinmimbs$time_extra$Time$Extra$posixToParts, zone, stamp);
		var rem = parts.cG % mult;
		return (!rem) ? A2($justinmimbs$time_extra$Time$Extra$partsToPosix, zone, parts) : A4($justinmimbs$time_extra$Time$Extra$add, 15, mult - rem, zone, stamp);
	});
var $justinmimbs$time_extra$Time$Extra$Second = 14;
var $terezka$intervals$Intervals$Time$ceilingSecond = F3(
	function (zone, mult, stamp) {
		var parts = A2(
			$justinmimbs$time_extra$Time$Extra$posixToParts,
			zone,
			A3($justinmimbs$time_extra$Time$Extra$ceiling, 14, zone, stamp));
		var rem = parts.c3 % mult;
		var _new = A2($justinmimbs$time_extra$Time$Extra$partsToPosix, zone, parts);
		return (!rem) ? _new : A4($justinmimbs$time_extra$Time$Extra$add, 14, mult - rem, zone, _new);
	});
var $justinmimbs$time_extra$Time$Extra$Year = 0;
var $terezka$intervals$Intervals$Time$ceilingYear = F3(
	function (zone, mult, stamp) {
		var parts = A2(
			$justinmimbs$time_extra$Time$Extra$posixToParts,
			zone,
			A3($justinmimbs$time_extra$Time$Extra$ceiling, 0, zone, stamp));
		var rem = parts.e5 % mult;
		var newYear = (!rem) ? parts.e5 : ((parts.e5 - rem) + mult);
		return A2(
			$justinmimbs$time_extra$Time$Extra$partsToPosix,
			zone,
			_Utils_update(
				parts,
				{e5: newYear}));
	});
var $terezka$intervals$Intervals$Time$ceilingUnit = F3(
	function (zone, unit, mult) {
		switch (unit) {
			case 0:
				return A2($terezka$intervals$Intervals$Time$ceilingMs, zone, mult);
			case 1:
				return A2($terezka$intervals$Intervals$Time$ceilingSecond, zone, mult);
			case 2:
				return A2($terezka$intervals$Intervals$Time$ceilingMinute, zone, mult);
			case 3:
				return A2($terezka$intervals$Intervals$Time$ceilingHour, zone, mult);
			case 4:
				return A2($terezka$intervals$Intervals$Time$ceilingDay, zone, mult);
			case 5:
				return A2($terezka$intervals$Intervals$Time$ceilingMonth, zone, mult);
			default:
				return A2($terezka$intervals$Intervals$Time$ceilingYear, zone, mult);
		}
	});
var $terezka$intervals$Intervals$Time$Day = 4;
var $terezka$intervals$Intervals$Time$Hour = 3;
var $terezka$intervals$Intervals$Time$Millisecond = 0;
var $terezka$intervals$Intervals$Time$Minute = 2;
var $terezka$intervals$Intervals$Time$Month = 5;
var $terezka$intervals$Intervals$Time$Second = 1;
var $terezka$intervals$Intervals$Time$Year = 6;
var $terezka$intervals$Intervals$Time$getChange = F3(
	function (zone, a, b) {
		var bP = A2($justinmimbs$time_extra$Time$Extra$posixToParts, zone, b);
		var aP = A2($justinmimbs$time_extra$Time$Extra$posixToParts, zone, a);
		return (!_Utils_eq(aP.e5, bP.e5)) ? 6 : ((!_Utils_eq(aP.iw, bP.iw)) ? 5 : ((!_Utils_eq(aP.dO, bP.dO)) ? 4 : ((!_Utils_eq(aP.ct, bP.ct)) ? 3 : ((!_Utils_eq(aP.cH, bP.cH)) ? 2 : ((!_Utils_eq(aP.c3, bP.c3)) ? 1 : 0)))));
	});
var $danhandrea$elm_time_extra$Util$isLeapYear = function (year) {
	return (!A2($elm$core$Basics$modBy, 400, year)) || ((!(!A2($elm$core$Basics$modBy, 100, year))) && (!A2($elm$core$Basics$modBy, 4, year)));
};
var $danhandrea$elm_time_extra$Month$days = F2(
	function (year, month) {
		switch (month) {
			case 0:
				return 31;
			case 1:
				return $danhandrea$elm_time_extra$Util$isLeapYear(year) ? 29 : 28;
			case 2:
				return 31;
			case 3:
				return 30;
			case 4:
				return 31;
			case 5:
				return 30;
			case 6:
				return 31;
			case 7:
				return 31;
			case 8:
				return 30;
			case 9:
				return 31;
			case 10:
				return 30;
			default:
				return 31;
		}
	});
var $danhandrea$elm_time_extra$TimeExtra$daysInMonth = $danhandrea$elm_time_extra$Month$days;
var $terezka$intervals$Intervals$Time$toMs = $elm$time$Time$posixToMillis;
var $terezka$intervals$Intervals$Time$getDiff = F3(
	function (zone, a, b) {
		var _v0 = (_Utils_cmp(
			$terezka$intervals$Intervals$Time$toMs(a),
			$terezka$intervals$Intervals$Time$toMs(b)) < 0) ? _Utils_Tuple2(
			A2($justinmimbs$time_extra$Time$Extra$posixToParts, zone, a),
			A2($justinmimbs$time_extra$Time$Extra$posixToParts, zone, b)) : _Utils_Tuple2(
			A2($justinmimbs$time_extra$Time$Extra$posixToParts, zone, b),
			A2($justinmimbs$time_extra$Time$Extra$posixToParts, zone, a));
		var aP = _v0.a;
		var bP = _v0.b;
		var dMsX = bP.cG - aP.cG;
		var dMs = (dMsX < 0) ? (1000 + dMsX) : dMsX;
		var dSecondX = (bP.c3 - aP.c3) + ((dMsX < 0) ? (-1) : 0);
		var dMinuteX = (bP.cH - aP.cH) + ((dSecondX < 0) ? (-1) : 0);
		var dHourX = (bP.ct - aP.ct) + ((dMinuteX < 0) ? (-1) : 0);
		var dDayX = (bP.dO - aP.dO) + ((dHourX < 0) ? (-1) : 0);
		var dDay = (dDayX < 0) ? (A2($danhandrea$elm_time_extra$TimeExtra$daysInMonth, bP.e5, bP.iw) + dDayX) : dDayX;
		var dMonthX = ($terezka$intervals$Intervals$Time$monthAsInt(bP.iw) - $terezka$intervals$Intervals$Time$monthAsInt(aP.iw)) + ((dDayX < 0) ? (-1) : 0);
		var dMonth = (dMonthX < 0) ? (12 + dMonthX) : dMonthX;
		var dHour = (dHourX < 0) ? (24 + dHourX) : dHourX;
		var dMinute = (dMinuteX < 0) ? (60 + dMinuteX) : dMinuteX;
		var dSecond = (dSecondX < 0) ? (60 + dSecondX) : dSecondX;
		var dYearX = (bP.e5 - aP.e5) + ((dMonthX < 0) ? (-1) : 0);
		var dYear = (dYearX < 0) ? ($terezka$intervals$Intervals$Time$monthAsInt(bP.iw) + dYearX) : dYearX;
		return {dO: dDay, ct: dHour, cG: dMs, cH: dMinute, iw: dMonth, c3: dSecond, e5: dYear};
	});
var $terezka$intervals$Intervals$Time$oneSecond = 1000;
var $terezka$intervals$Intervals$Time$oneMinute = $terezka$intervals$Intervals$Time$oneSecond * 60;
var $terezka$intervals$Intervals$Time$oneHour = $terezka$intervals$Intervals$Time$oneMinute * 60;
var $terezka$intervals$Intervals$Time$oneDay = $terezka$intervals$Intervals$Time$oneHour * 24;
var $terezka$intervals$Intervals$Time$oneMs = 1;
var $terezka$intervals$Intervals$Time$getNumOfTicks = F5(
	function (zone, unit, mult, a, b) {
		var div = F2(
			function (n1, n2) {
				return $elm$core$Basics$floor(n1 / n2);
			});
		var timeDiff = function (ms) {
			var ceiled = A4($terezka$intervals$Intervals$Time$ceilingUnit, zone, unit, mult, a);
			return (_Utils_cmp(
				$terezka$intervals$Intervals$Time$toMs(ceiled),
				$terezka$intervals$Intervals$Time$toMs(b)) > 0) ? (-1) : A2(
				div,
				A2(
					div,
					$terezka$intervals$Intervals$Time$toMs(b) - $terezka$intervals$Intervals$Time$toMs(ceiled),
					ms),
				mult);
		};
		var diff = function (property) {
			var ceiled = A4($terezka$intervals$Intervals$Time$ceilingUnit, zone, unit, mult, a);
			return (_Utils_cmp(
				$terezka$intervals$Intervals$Time$toMs(ceiled),
				$terezka$intervals$Intervals$Time$toMs(b)) > 0) ? (-1) : A2(
				div,
				property(
					A3($terezka$intervals$Intervals$Time$getDiff, zone, ceiled, b)),
				mult);
		};
		switch (unit) {
			case 0:
				return timeDiff($terezka$intervals$Intervals$Time$oneMs) + 1;
			case 1:
				return timeDiff($terezka$intervals$Intervals$Time$oneSecond) + 1;
			case 2:
				return timeDiff($terezka$intervals$Intervals$Time$oneMinute) + 1;
			case 3:
				return timeDiff($terezka$intervals$Intervals$Time$oneHour) + 1;
			case 4:
				return timeDiff($terezka$intervals$Intervals$Time$oneDay) + 1;
			case 5:
				return diff(
					function (d) {
						return d.iw + (d.e5 * 12);
					}) + 1;
			default:
				return diff(
					function ($) {
						return $.e5;
					}) + 1;
		}
	});
var $terezka$intervals$Intervals$Time$largerUnit = function (unit) {
	switch (unit) {
		case 0:
			return $elm$core$Maybe$Just(1);
		case 1:
			return $elm$core$Maybe$Just(2);
		case 2:
			return $elm$core$Maybe$Just(3);
		case 3:
			return $elm$core$Maybe$Just(4);
		case 4:
			return $elm$core$Maybe$Just(5);
		case 5:
			return $elm$core$Maybe$Just(6);
		default:
			return $elm$core$Maybe$Nothing;
	}
};
var $terezka$intervals$Intervals$Time$niceMultiples = function (unit) {
	switch (unit) {
		case 0:
			return _List_fromArray(
				[1, 2, 5, 10, 20, 25, 50, 100, 200, 500]);
		case 1:
			return _List_fromArray(
				[1, 2, 5, 10, 15, 30]);
		case 2:
			return _List_fromArray(
				[1, 2, 5, 10, 15, 30]);
		case 3:
			return _List_fromArray(
				[1, 2, 3, 4, 6, 8, 12]);
		case 4:
			return _List_fromArray(
				[1, 2, 3, 7, 14]);
		case 5:
			return _List_fromArray(
				[1, 2, 3, 4, 6]);
		default:
			return _List_fromArray(
				[1, 2, 5, 10, 20, 25, 50, 100, 200, 500, 1000, 10000, 1000000, 10000000]);
	}
};
var $terezka$intervals$Intervals$Time$toBestUnit = F4(
	function (zone, amount, min, max) {
		var toNice = function (unit) {
			toNice:
			while (true) {
				var niceNums = $terezka$intervals$Intervals$Time$niceMultiples(unit);
				var maybeNiceNum = A2(
					$elm$core$List$filter,
					function (n) {
						return _Utils_cmp(
							A5($terezka$intervals$Intervals$Time$getNumOfTicks, zone, unit, n, min, max),
							amount) < 1;
					},
					niceNums);
				var div = F2(
					function (n1, n2) {
						return $elm$core$Basics$ceiling(n1 / n2);
					});
				var _v0 = $elm$core$List$head(maybeNiceNum);
				if (!_v0.$) {
					var niceNum = _v0.a;
					return _Utils_Tuple2(unit, niceNum);
				} else {
					var _v1 = $terezka$intervals$Intervals$Time$largerUnit(unit);
					if (!_v1.$) {
						var larger = _v1.a;
						var $temp$unit = larger;
						unit = $temp$unit;
						continue toNice;
					} else {
						return _Utils_Tuple2(6, 100000000);
					}
				}
			}
		};
		return toNice(0);
	});
var $terezka$intervals$Intervals$Time$toExtraUnit = function (unit) {
	switch (unit) {
		case 0:
			return 15;
		case 1:
			return 14;
		case 2:
			return 13;
		case 3:
			return 12;
		case 4:
			return 11;
		case 5:
			return 2;
		default:
			return 0;
	}
};
var $terezka$intervals$Intervals$Time$unitToInt = function (unit) {
	switch (unit) {
		case 0:
			return 0;
		case 1:
			return 1;
		case 2:
			return 2;
		case 3:
			return 3;
		case 4:
			return 4;
		case 5:
			return 5;
		default:
			return 6;
	}
};
var $terezka$intervals$Intervals$Time$values = F4(
	function (zone, maxMmount, min, max) {
		var _v0 = A4($terezka$intervals$Intervals$Time$toBestUnit, zone, maxMmount, min, max);
		var unit = _v0.a;
		var mult = _v0.b;
		var amount = A5($terezka$intervals$Intervals$Time$getNumOfTicks, zone, unit, mult, min, max);
		var initial = A4($terezka$intervals$Intervals$Time$ceilingUnit, zone, unit, mult, min);
		var tUnit = $terezka$intervals$Intervals$Time$toExtraUnit(unit);
		var toTick = F3(
			function (x, timestamp, change) {
				return {
					fz: (_Utils_cmp(
						$terezka$intervals$Intervals$Time$unitToInt(change),
						$terezka$intervals$Intervals$Time$unitToInt(unit)) > 0) ? $elm$core$Maybe$Just(change) : $elm$core$Maybe$Nothing,
					cB: !x,
					iU: mult,
					km: timestamp,
					kD: unit,
					dm: zone
				};
			});
		var toTicks = F2(
			function (xs, acc) {
				toTicks:
				while (true) {
					if (xs.b) {
						var x = xs.a;
						var rest = xs.b;
						var prev = A4($justinmimbs$time_extra$Time$Extra$add, tUnit, (x - 1) * mult, zone, initial);
						var curr = A4($justinmimbs$time_extra$Time$Extra$add, tUnit, x * mult, zone, initial);
						var change = A3($terezka$intervals$Intervals$Time$getChange, zone, prev, curr);
						var $temp$xs = rest,
							$temp$acc = A2(
							$elm$core$List$cons,
							A3(toTick, x, curr, change),
							acc);
						xs = $temp$xs;
						acc = $temp$acc;
						continue toTicks;
					} else {
						return acc;
					}
				}
			});
		return $elm$core$List$reverse(
			A2(
				toTicks,
				A2($elm$core$List$range, 0, amount - 1),
				_List_Nil));
	});
var $terezka$intervals$Intervals$times = F3(
	function (zone, amount, range) {
		var toUnit = function (unit) {
			switch (unit) {
				case 0:
					return 0;
				case 1:
					return 1;
				case 2:
					return 2;
				case 3:
					return 3;
				case 4:
					return 4;
				case 5:
					return 5;
				default:
					return 6;
			}
		};
		var translateUnit = function (time) {
			return {
				fz: A2($elm$core$Maybe$map, toUnit, time.fz),
				cB: time.cB,
				iU: time.iU,
				km: time.km,
				kD: toUnit(time.kD),
				dm: time.dm
			};
		};
		var fromMs = function (ts) {
			return $elm$time$Time$millisToPosix(
				$elm$core$Basics$round(ts));
		};
		return A2(
			$elm$core$List$map,
			translateUnit,
			A4(
				$terezka$intervals$Intervals$Time$values,
				zone,
				amount,
				fromMs(range.ac),
				fromMs(range.ef)));
	});
var $terezka$elm_charts$Internal$Svg$times = function (zone) {
	return F2(
		function (i, b) {
			return A3(
				$terezka$intervals$Intervals$times,
				zone,
				i,
				{ef: b.ef, ac: b.ac});
		});
};
var $terezka$elm_charts$Chart$Svg$times = $terezka$elm_charts$Internal$Svg$times;
var $terezka$elm_charts$Chart$generateValues = F4(
	function (amount, tick, maybeFormat, axis) {
		var toTickValues = F2(
			function (toValue, toString) {
				return $elm$core$List$map(
					function (i) {
						return {
							al: function () {
								if (!maybeFormat.$) {
									var formatter = maybeFormat.a;
									return formatter(
										toValue(i));
								} else {
									return toString(i);
								}
							}(),
							bP: toValue(i)
						};
					});
			});
		switch (tick.$) {
			case 0:
				return A3(
					toTickValues,
					$elm$core$Basics$identity,
					$elm$core$String$fromFloat,
					A3($terezka$elm_charts$Chart$Svg$generate, amount, $terezka$elm_charts$Chart$Svg$floats, axis));
			case 1:
				return A3(
					toTickValues,
					$elm$core$Basics$toFloat,
					$elm$core$String$fromInt,
					A3($terezka$elm_charts$Chart$Svg$generate, amount, $terezka$elm_charts$Chart$Svg$ints, axis));
			default:
				var zone = tick.a;
				return A3(
					toTickValues,
					A2(
						$elm$core$Basics$composeL,
						A2($elm$core$Basics$composeL, $elm$core$Basics$toFloat, $elm$time$Time$posixToMillis),
						function ($) {
							return $.km;
						}),
					$terezka$elm_charts$Chart$Svg$formatTime(zone),
					A3(
						$terezka$elm_charts$Chart$Svg$generate,
						amount,
						$terezka$elm_charts$Chart$Svg$times(zone),
						axis));
		}
	});
var $terezka$elm_charts$Chart$Attributes$zero = function (b) {
	return A3($elm$core$Basics$clamp, b.ac, b.ef, 0);
};
var $terezka$elm_charts$Chart$yLabels = function (edits) {
	var toTicks = F2(
		function (p, config) {
			return A4(
				$terezka$elm_charts$Chart$generateValues,
				config.ah,
				config.ak,
				config.M,
				A2($terezka$elm_charts$Internal$Helpers$apply, config.E, p.ck));
		});
	var toTickValues = F3(
		function (p, config, ts) {
			return (!config.l) ? ts : _Utils_update(
				ts,
				{
					ag: _Utils_ap(
						ts.ag,
						A2(
							$elm$core$List$map,
							function ($) {
								return $.bP;
							},
							A2(toTicks, p, config)))
				});
		});
	var toConfig = function (p) {
		return A2(
			$terezka$elm_charts$Internal$Helpers$apply,
			edits,
			{ah: 5, o: $elm$core$Maybe$Nothing, g: _List_Nil, U: '#808BAB', q: $elm$core$Maybe$Nothing, f: false, r: $elm$core$Maybe$Nothing, M: $elm$core$Maybe$Nothing, ak: $terezka$elm_charts$Internal$Svg$Floats, l: false, s: false, E: _List_Nil, v: $terezka$elm_charts$Chart$Attributes$zero, w: 0, y: false, m: -10, n: 3});
	};
	return A3(
		$terezka$elm_charts$Chart$LabelsElement,
		toConfig,
		toTickValues,
		F2(
			function (p, config) {
				var _default = $terezka$elm_charts$Internal$Svg$defaultLabel;
				var toLabel = function (item) {
					return A4(
						$terezka$elm_charts$Internal$Svg$label,
						p,
						_Utils_update(
							_default,
							{
								o: function () {
									var _v0 = config.o;
									if (_v0.$ === 1) {
										return $elm$core$Maybe$Just(
											config.f ? 1 : 0);
									} else {
										var anchor = _v0.a;
										return $elm$core$Maybe$Just(anchor);
									}
								}(),
								g: config.g,
								U: config.U,
								q: config.q,
								r: config.r,
								s: config.s,
								w: config.w,
								y: config.y,
								m: config.f ? (-config.m) : config.m,
								n: config.n
							}),
						_List_fromArray(
							[
								$elm$svg$Svg$text(item.al)
							]),
						{
							e4: config.v(p.e4),
							ck: item.bP
						});
				};
				return A2(
					$elm$svg$Svg$g,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$class('elm-charts__y-labels')
						]),
					A2(
						$elm$core$List$map,
						toLabel,
						A2(toTicks, p, config)));
			}));
};
var $author$project$DeliveredCharts$viewBarChart = function (cfg) {
	var barProps = A2(
		$elm$core$List$map,
		function (s) {
			return A2(
				$terezka$elm_charts$Chart$named,
				s.O,
				A2(
					$terezka$elm_charts$Chart$bar,
					s.S,
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$Attributes$color(s.U)
						])));
		},
		cfg.aF);
	var properties = function () {
		var _v0 = cfg.bh;
		if (!_v0) {
			return barProps;
		} else {
			return _List_fromArray(
				[
					$terezka$elm_charts$Chart$stacked(barProps)
				]);
		}
	}();
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('elm-chart-card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$h4,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-title')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(cfg.ay)
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-subtitle')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(cfg.af)
					])),
				A2(
				$terezka$elm_charts$Chart$chart,
				_List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$height(380),
						$terezka$elm_charts$Chart$Attributes$width(640),
						A2(
						$terezka$elm_charts$Chart$Events$onMouseMove,
						cfg.ae,
						$terezka$elm_charts$Chart$Events$getNearest($terezka$elm_charts$Chart$Item$bars)),
						$terezka$elm_charts$Chart$Events$onMouseLeave(
						cfg.ae(_List_Nil)),
						$terezka$elm_charts$Chart$Attributes$attrs(
						_List_fromArray(
							[
								$elm$svg$Svg$Attributes$style('overflow: visible;'),
								$elm$svg$Svg$Attributes$preserveAspectRatio('none')
							])),
						$terezka$elm_charts$Chart$Attributes$margin(
						{ds: 74, ec: 70, eE: 0, eX: 20})
					]),
				_Utils_ap(
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$yLabels(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$withGrid,
									$terezka$elm_charts$Chart$Attributes$format(
									function (v) {
										return A2($author$project$DeliveredCharts$formatValue, cfg._, v);
									})
								])),
							A3($terezka$elm_charts$Chart$bars, _List_Nil, properties, cfg.a5),
							A2(
							$terezka$elm_charts$Chart$binLabels,
							function ($) {
								return $.kG;
							},
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$moveDown(50),
									$terezka$elm_charts$Chart$Attributes$rotate(-35),
									$terezka$elm_charts$Chart$Attributes$alignRight
								]))
						]),
					A2(
						$elm$core$List$map,
						function (item) {
							return A4(
								$terezka$elm_charts$Chart$tooltip,
								item,
								_List_fromArray(
									[
										$terezka$elm_charts$Chart$Attributes$background('var(--chart-bg)'),
										$terezka$elm_charts$Chart$Attributes$border('var(--border)')
									]),
								_List_fromArray(
									[
										A2($elm$html$Html$Attributes$style, 'color', 'var(--chart-text)')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										A3($author$project$DeliveredCharts$tooltipText, cfg.aF, cfg._, item))
									]));
						},
						cfg.aw))),
				$author$project$DeliveredCharts$viewLegend(cfg.aF)
			]));
};
var $terezka$elm_charts$Chart$Attributes$amount = function (value) {
	return function (config) {
		return _Utils_update(
			config,
			{ah: value});
	};
};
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
var $author$project$DeliveredCharts$niceAxisStep = F2(
	function (maxVal, maxTicks) {
		if (maxVal <= 0) {
			return 1;
		} else {
			var rawStep = maxVal / maxTicks;
			var magnitude = A2(
				$elm$core$Basics$pow,
				10,
				$elm$core$Basics$floor(
					A2($elm$core$Basics$logBase, 10, rawStep)));
			var normalized = rawStep / magnitude;
			var nice = (normalized <= 1) ? 1 : ((normalized <= 2) ? 2 : ((normalized <= 5) ? 5 : 10));
			return nice * magnitude;
		}
	});
var $author$project$DeliveredCharts$axisMaxForValues = function (values) {
	var rawMax = A2(
		$elm$core$Maybe$withDefault,
		0,
		$elm$core$List$maximum(values));
	var rawMax_ = (rawMax <= 0) ? 1 : rawMax;
	var step = A2($author$project$DeliveredCharts$niceAxisStep, rawMax_, 5);
	return $elm$core$Basics$ceiling(rawMax_ / step) * step;
};
var $terezka$elm_charts$Internal$Coordinates$center = function (pos) {
	return {e4: pos.bm + ((pos.bS - pos.bm) / 2), ck: pos.kQ + ((pos.dl - pos.kQ) / 2)};
};
var $terezka$elm_charts$Internal$Many$fromPoint = function (point) {
	return {bm: point.e4, bS: point.e4, kQ: point.ck, dl: point.ck};
};
var $terezka$elm_charts$Internal$Item$Dot = function (a) {
	return {$: 0, a: a};
};
var $terezka$elm_charts$Internal$Item$isDot = function (_v0) {
	var meta = _v0.a;
	var item = _v0.b;
	var _v1 = meta.jG;
	if (!_v1.$) {
		var dot = _v1.a;
		return $elm$core$Maybe$Just(
			A2(
				$terezka$elm_charts$Internal$Item$Rendered,
				{U: meta.U, f6: meta.f6, hb: meta.hb, hi: meta.hi, O: meta.O, jG: dot, ko: $terezka$elm_charts$Internal$Item$Dot, kv: meta.kv, bm: meta.bm, bS: meta.bS, ck: meta.ck},
				item));
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $terezka$elm_charts$Internal$Many$dots = function () {
	var centerPosition = function (item) {
		return $terezka$elm_charts$Internal$Many$fromPoint(
			$terezka$elm_charts$Internal$Coordinates$center(
				$terezka$elm_charts$Internal$Item$getTopLevelPosition(item)));
	};
	return A2(
		$terezka$elm_charts$Internal$Many$Remodel,
		centerPosition,
		$elm$core$List$filterMap($terezka$elm_charts$Internal$Item$isDot));
}();
var $terezka$elm_charts$Chart$Item$dots = $terezka$elm_charts$Internal$Many$dots;
var $terezka$elm_charts$Internal$Item$isReal = function (_v0) {
	var meta = _v0.a;
	return meta.hi;
};
var $terezka$elm_charts$Internal$Many$real = A2(
	$terezka$elm_charts$Internal$Many$Remodel,
	$terezka$elm_charts$Internal$Item$getTopLevelPosition,
	$elm$core$List$filter($terezka$elm_charts$Internal$Item$isReal));
var $terezka$elm_charts$Chart$Item$real = $terezka$elm_charts$Internal$Many$real;
var $terezka$elm_charts$Chart$eachDot = function (func) {
	return $terezka$elm_charts$Chart$SubElements(
		F2(
			function (p, is) {
				return A2(
					$elm$core$List$concatMap,
					func(p),
					A2(
						$terezka$elm_charts$Chart$Item$apply,
						A2($terezka$elm_charts$Chart$Item$andThen, $terezka$elm_charts$Chart$Item$real, $terezka$elm_charts$Chart$Item$dots),
						is));
			}));
};
var $terezka$elm_charts$Chart$Item$getCenter = function (p) {
	return A2(
		$elm$core$Basics$composeR,
		$terezka$elm_charts$Internal$Item$getPositionIn(p),
		$terezka$elm_charts$Internal$Coordinates$center);
};
var $terezka$elm_charts$Internal$Item$getY = function (_v0) {
	var meta = _v0.a;
	return meta.ck;
};
var $terezka$elm_charts$Chart$Item$getY = $terezka$elm_charts$Internal$Item$getY;
var $terezka$elm_charts$Chart$dotLabels = function (edits) {
	return $terezka$elm_charts$Chart$eachDot(
		F2(
			function (p, item) {
				var config = A2(
					$terezka$elm_charts$Internal$Helpers$apply,
					edits,
					_Utils_update(
						$terezka$elm_charts$Chart$defaultLabel,
						{A: $terezka$elm_charts$Chart$Item$getCenter}));
				var text = function () {
					var _v1 = config.M;
					if (!_v1.$) {
						var formatting = _v1.a;
						return formatting(item);
					} else {
						return $elm$core$String$fromFloat(
							$terezka$elm_charts$Chart$Item$getY(item));
					}
				}();
				return _List_fromArray(
					[
						$terezka$elm_charts$Chart$svg(
						function (_v0) {
							return A4(
								$terezka$elm_charts$Internal$Svg$label,
								p,
								$terezka$elm_charts$Chart$toLabelFromItemLabel(config),
								_List_fromArray(
									[
										$elm$svg$Svg$text(text)
									]),
								A2(config.A, p, item));
						})
					]);
			}));
};
var $terezka$elm_charts$Chart$Attributes$exactly = F3(
	function (exact, _v0, _v1) {
		return exact;
	});
var $terezka$elm_charts$Chart$Attributes$flip = function (config) {
	return _Utils_update(
		config,
		{f: true});
};
var $terezka$elm_charts$Chart$Attributes$highest = F2(
	function (v, edit) {
		return function (b) {
			return _Utils_update(
				b,
				{
					ef: A3(edit, v, b.ef, b.f4)
				});
		};
	});
var $terezka$elm_charts$Internal$Svg$Linear = 0;
var $terezka$elm_charts$Chart$Attributes$linear = function (config) {
	return _Utils_update(
		config,
		{
			ir: $elm$core$Maybe$Just(0)
		});
};
var $terezka$elm_charts$Chart$interpolated = F2(
	function (y, inter) {
		return A2(
			$terezka$elm_charts$Internal$Property$notStacked,
			A2($elm$core$Basics$composeR, y, $elm$core$Maybe$Just),
			_Utils_ap(
				_List_fromArray(
					[$terezka$elm_charts$Chart$Attributes$linear]),
				inter));
	});
var $terezka$elm_charts$Chart$Attributes$limits = function (value) {
	return function (config) {
		return _Utils_update(
			config,
			{E: value});
	};
};
var $terezka$elm_charts$Chart$Attributes$moveUp = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{n: config.n - v});
	};
};
var $author$project$DeliveredCharts$paretoBarColor = $author$project$DeliveredCharts$colorAt(0);
var $author$project$DeliveredCharts$paretoLineColor = '#C00000';
var $elm$core$List$sortBy = _List_sortBy;
var $author$project$DeliveredCharts$paretoPoints = function (pairs) {
	var total = $elm$core$List$sum(
		A2($elm$core$List$map, $elm$core$Tuple$second, pairs));
	var sorted = A2(
		$elm$core$List$sortBy,
		function (_v5) {
			var v = _v5.b;
			return -v;
		},
		pairs);
	var lastIndex = $elm$core$List$length(sorted) - 1;
	var step = F3(
		function (i, _v3, _v4) {
			var cat = _v3.a;
			var v = _v3.b;
			var running = _v4.a;
			var acc = _v4.b;
			var running_ = running + v;
			var frac = (total <= 0) ? 0 : (_Utils_eq(i, lastIndex) ? 1.0 : (running_ / total));
			return _Utils_Tuple2(
				running_,
				A2(
					$elm$core$List$cons,
					_Utils_Tuple3(cat, v, frac),
					acc));
		});
	var withFractions = $elm$core$List$reverse(
		A3(
			$elm$core$List$foldl,
			F2(
				function (_v2, acc) {
					var i = _v2.a;
					var pair = _v2.b;
					return A3(step, i, pair, acc);
				}),
			_Utils_Tuple2(0, _List_Nil),
			A2($elm$core$List$indexedMap, $elm$core$Tuple$pair, sorted)).b);
	var axisMax = $author$project$DeliveredCharts$axisMaxForValues(
		A2(
			$elm$core$List$map,
			function (_v1) {
				var v = _v1.b;
				return v;
			},
			withFractions));
	return A2(
		$elm$core$List$indexedMap,
		F2(
			function (i, _v0) {
				var cat = _v0.a;
				var v = _v0.b;
				var frac = _v0.c;
				return {bX: cat, cA: i, cC: frac * axisMax, b9: frac * 100, bP: v};
			}),
		withFractions);
};
var $author$project$DeliveredCharts$paretoTooltipText = F2(
	function (decimals, item) {
		var p = $terezka$elm_charts$Chart$Item$getData(item);
		return p.bX + (': ' + (A2($author$project$DeliveredCharts$formatValue, decimals, p.bP) + (' (Cumulative: ' + ($elm$core$String$fromInt(
			$elm$core$Basics$round(p.b9)) + '%)'))));
	});
var $terezka$elm_charts$Chart$Attributes$pinned = function (value) {
	return function (config) {
		return _Utils_update(
			config,
			{v: value});
	};
};
var $terezka$elm_charts$Chart$SeriesElement = F4(
	function (a, b, c, d) {
		return {$: 1, a: a, b: b, c: c, d: d};
	});
var $terezka$elm_charts$Internal$Legend$LineLegend = F3(
	function (a, b, c) {
		return {$: 1, a: a, b: b, c: c};
	});
var $terezka$elm_charts$Internal$Svg$defaultInterpolation = {g: _List_Nil, U: $terezka$elm_charts$Internal$Helpers$pink, bZ: _List_Nil, cp: $elm$core$Maybe$Nothing, ir: $elm$core$Maybe$Nothing, ao: 0, kM: 1};
var $terezka$elm_charts$Internal$Helpers$noChange = $elm$core$Basics$identity;
var $terezka$elm_charts$Chart$Attributes$opacity = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{ao: v});
	};
};
var $terezka$elm_charts$Internal$Legend$toDotLegends = F2(
	function (elIndex, properties) {
		var toInterConfig = function (attrs) {
			return A2($terezka$elm_charts$Internal$Helpers$apply, attrs, $terezka$elm_charts$Internal$Svg$defaultInterpolation);
		};
		var toDotLegend = F3(
			function (props, prop, colorIndex) {
				var defaultOpacity = ($elm$core$List$length(props) > 1) ? 0.4 : 0;
				var interAttr = _Utils_ap(
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$Attributes$color(
							$terezka$elm_charts$Internal$Helpers$toDefaultColor(colorIndex)),
							$terezka$elm_charts$Chart$Attributes$opacity(defaultOpacity)
						]),
					prop.hg);
				var interConfig = toInterConfig(interAttr);
				var defaultName = 'Property #' + $elm$core$String$fromInt(colorIndex + 1);
				var defaultAttrs = _List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$color(interConfig.U),
						$terezka$elm_charts$Chart$Attributes$border(interConfig.U),
						_Utils_eq(interConfig.ir, $elm$core$Maybe$Nothing) ? $terezka$elm_charts$Chart$Attributes$circle : $terezka$elm_charts$Internal$Helpers$noChange
					]);
				var dotAttrs = _Utils_ap(defaultAttrs, prop.jG);
				return A3(
					$terezka$elm_charts$Internal$Legend$LineLegend,
					A2($elm$core$Maybe$withDefault, defaultName, prop.eW),
					interAttr,
					dotAttrs);
			});
		return A2(
			$elm$core$List$indexedMap,
			F2(
				function (propIndex, f) {
					return f(elIndex + propIndex);
				}),
			A2(
				$elm$core$List$concatMap,
				function (ps) {
					return A2(
						$elm$core$List$map,
						toDotLegend(ps),
						ps);
				},
				A2($elm$core$List$map, $terezka$elm_charts$Internal$Property$toConfigs, properties)));
	});
var $terezka$elm_charts$Internal$Coordinates$Point = F2(
	function (x, y) {
		return {e4: x, ck: y};
	});
var $elm$svg$Svg$Attributes$fillRule = _VirtualDom_attribute('fill-rule');
var $terezka$elm_charts$Internal$Interpolation$linear = $elm$core$List$map(
	$elm$core$List$map(
		function (_v0) {
			var x = _v0.e4;
			var y = _v0.ck;
			return A2($terezka$elm_charts$Internal$Commands$Line, x, y);
		}));
var $terezka$elm_charts$Internal$Interpolation$First = {$: 0};
var $terezka$elm_charts$Internal$Interpolation$Previous = function (a) {
	return {$: 1, a: a};
};
var $terezka$elm_charts$Internal$Interpolation$monotoneCurve = F4(
	function (point0, point1, tangent0, tangent1) {
		var dx = (point1.e4 - point0.e4) / 3;
		return A6($terezka$elm_charts$Internal$Commands$CubicBeziers, point0.e4 + dx, point0.ck + (dx * tangent0), point1.e4 - dx, point1.ck - (dx * tangent1), point1.e4, point1.ck);
	});
var $terezka$elm_charts$Internal$Interpolation$slope2 = F3(
	function (point0, point1, t) {
		var h = point1.e4 - point0.e4;
		return (!(!h)) ? ((((3 * (point1.ck - point0.ck)) / h) - t) / 2) : t;
	});
var $terezka$elm_charts$Internal$Interpolation$sign = function (x) {
	return (x < 0) ? (-1) : 1;
};
var $terezka$elm_charts$Internal$Interpolation$toH = F2(
	function (h0, h1) {
		return (!h0) ? ((h1 < 0) ? (0 * (-1)) : h1) : h0;
	});
var $terezka$elm_charts$Internal$Interpolation$slope3 = F3(
	function (point0, point1, point2) {
		var h1 = point2.e4 - point1.e4;
		var h0 = point1.e4 - point0.e4;
		var s0h = A2($terezka$elm_charts$Internal$Interpolation$toH, h0, h1);
		var s0 = (point1.ck - point0.ck) / s0h;
		var s1h = A2($terezka$elm_charts$Internal$Interpolation$toH, h1, h0);
		var s1 = (point2.ck - point1.ck) / s1h;
		var p = ((s0 * h1) + (s1 * h0)) / (h0 + h1);
		var slope = ($terezka$elm_charts$Internal$Interpolation$sign(s0) + $terezka$elm_charts$Internal$Interpolation$sign(s1)) * A2(
			$elm$core$Basics$min,
			A2(
				$elm$core$Basics$min,
				$elm$core$Basics$abs(s0),
				$elm$core$Basics$abs(s1)),
			0.5 * $elm$core$Basics$abs(p));
		return $elm$core$Basics$isNaN(slope) ? 0 : slope;
	});
var $terezka$elm_charts$Internal$Interpolation$monotonePart = F2(
	function (points, _v0) {
		var tangent = _v0.a;
		var commands = _v0.b;
		var _v1 = _Utils_Tuple2(tangent, points);
		_v1$4:
		while (true) {
			if (!_v1.a.$) {
				if (_v1.b.b && _v1.b.b.b) {
					if (_v1.b.b.b.b) {
						var _v2 = _v1.a;
						var _v3 = _v1.b;
						var p0 = _v3.a;
						var _v4 = _v3.b;
						var p1 = _v4.a;
						var _v5 = _v4.b;
						var p2 = _v5.a;
						var rest = _v5.b;
						var t1 = A3($terezka$elm_charts$Internal$Interpolation$slope3, p0, p1, p2);
						var t0 = A3($terezka$elm_charts$Internal$Interpolation$slope2, p0, p1, t1);
						return A2(
							$terezka$elm_charts$Internal$Interpolation$monotonePart,
							A2(
								$elm$core$List$cons,
								p1,
								A2($elm$core$List$cons, p2, rest)),
							_Utils_Tuple2(
								$terezka$elm_charts$Internal$Interpolation$Previous(t1),
								_Utils_ap(
									commands,
									_List_fromArray(
										[
											A4($terezka$elm_charts$Internal$Interpolation$monotoneCurve, p0, p1, t0, t1)
										]))));
					} else {
						var _v9 = _v1.a;
						var _v10 = _v1.b;
						var p0 = _v10.a;
						var _v11 = _v10.b;
						var p1 = _v11.a;
						var t1 = A3($terezka$elm_charts$Internal$Interpolation$slope3, p0, p1, p1);
						return _Utils_Tuple2(
							$terezka$elm_charts$Internal$Interpolation$Previous(t1),
							_Utils_ap(
								commands,
								_List_fromArray(
									[
										A4($terezka$elm_charts$Internal$Interpolation$monotoneCurve, p0, p1, t1, t1),
										A2($terezka$elm_charts$Internal$Commands$Line, p1.e4, p1.ck)
									])));
					}
				} else {
					break _v1$4;
				}
			} else {
				if (_v1.b.b && _v1.b.b.b) {
					if (_v1.b.b.b.b) {
						var t0 = _v1.a.a;
						var _v6 = _v1.b;
						var p0 = _v6.a;
						var _v7 = _v6.b;
						var p1 = _v7.a;
						var _v8 = _v7.b;
						var p2 = _v8.a;
						var rest = _v8.b;
						var t1 = A3($terezka$elm_charts$Internal$Interpolation$slope3, p0, p1, p2);
						return A2(
							$terezka$elm_charts$Internal$Interpolation$monotonePart,
							A2(
								$elm$core$List$cons,
								p1,
								A2($elm$core$List$cons, p2, rest)),
							_Utils_Tuple2(
								$terezka$elm_charts$Internal$Interpolation$Previous(t1),
								_Utils_ap(
									commands,
									_List_fromArray(
										[
											A4($terezka$elm_charts$Internal$Interpolation$monotoneCurve, p0, p1, t0, t1)
										]))));
					} else {
						var t0 = _v1.a.a;
						var _v12 = _v1.b;
						var p0 = _v12.a;
						var _v13 = _v12.b;
						var p1 = _v13.a;
						var t1 = A3($terezka$elm_charts$Internal$Interpolation$slope3, p0, p1, p1);
						return _Utils_Tuple2(
							$terezka$elm_charts$Internal$Interpolation$Previous(t1),
							_Utils_ap(
								commands,
								_List_fromArray(
									[
										A4($terezka$elm_charts$Internal$Interpolation$monotoneCurve, p0, p1, t0, t1),
										A2($terezka$elm_charts$Internal$Commands$Line, p1.e4, p1.ck)
									])));
					}
				} else {
					break _v1$4;
				}
			}
		}
		return _Utils_Tuple2(tangent, commands);
	});
var $terezka$elm_charts$Internal$Interpolation$monotoneSection = F2(
	function (points, _v0) {
		var tangent = _v0.a;
		var acc = _v0.b;
		var _v1 = function () {
			if (points.b) {
				var p0 = points.a;
				var rest = points.b;
				return A2(
					$terezka$elm_charts$Internal$Interpolation$monotonePart,
					A2($elm$core$List$cons, p0, rest),
					_Utils_Tuple2(
						tangent,
						_List_fromArray(
							[
								A2($terezka$elm_charts$Internal$Commands$Line, p0.e4, p0.ck)
							])));
			} else {
				return _Utils_Tuple2(tangent, _List_Nil);
			}
		}();
		var t0 = _v1.a;
		var commands = _v1.b;
		return _Utils_Tuple2(
			t0,
			A2($elm$core$List$cons, commands, acc));
	});
var $terezka$elm_charts$Internal$Interpolation$monotone = function (sections) {
	return A3(
		$elm$core$List$foldr,
		$terezka$elm_charts$Internal$Interpolation$monotoneSection,
		_Utils_Tuple2($terezka$elm_charts$Internal$Interpolation$First, _List_Nil),
		sections).b;
};
var $terezka$elm_charts$Internal$Interpolation$Point = F2(
	function (x, y) {
		return {e4: x, ck: y};
	});
var $terezka$elm_charts$Internal$Interpolation$after = F2(
	function (a, b) {
		return _List_fromArray(
			[
				a,
				A2($terezka$elm_charts$Internal$Interpolation$Point, b.e4, a.ck),
				b
			]);
	});
var $terezka$elm_charts$Internal$Interpolation$stepped = function (sections) {
	var expand = F2(
		function (result, section) {
			expand:
			while (true) {
				if (section.b) {
					if (section.b.b) {
						var a = section.a;
						var _v1 = section.b;
						var b = _v1.a;
						var rest = _v1.b;
						var $temp$result = _Utils_ap(
							result,
							A2($terezka$elm_charts$Internal$Interpolation$after, a, b)),
							$temp$section = A2($elm$core$List$cons, b, rest);
						result = $temp$result;
						section = $temp$section;
						continue expand;
					} else {
						var last = section.a;
						return result;
					}
				} else {
					return result;
				}
			}
		});
	return A2(
		$elm$core$List$map,
		A2(
			$elm$core$Basics$composeR,
			expand(_List_Nil),
			$elm$core$List$map(
				function (_v2) {
					var x = _v2.e4;
					var y = _v2.ck;
					return A2($terezka$elm_charts$Internal$Commands$Line, x, y);
				})),
		sections);
};
var $terezka$elm_charts$Internal$Svg$last = function (list) {
	return $elm$core$List$head(
		A2(
			$elm$core$List$drop,
			$elm$core$List$length(list) - 1,
			list));
};
var $terezka$elm_charts$Internal$Svg$withBorder = F2(
	function (stuff, func) {
		if (stuff.b) {
			var first = stuff.a;
			var rest = stuff.b;
			return $elm$core$Maybe$Just(
				A2(
					func,
					first,
					A2(
						$elm$core$Maybe$withDefault,
						first,
						$terezka$elm_charts$Internal$Svg$last(rest))));
		} else {
			return $elm$core$Maybe$Nothing;
		}
	});
var $terezka$elm_charts$Internal$Svg$toCommands = F4(
	function (method, toX, toY, data) {
		var toSets = F2(
			function (ps, cmds) {
				return A2(
					$terezka$elm_charts$Internal$Svg$withBorder,
					ps,
					F2(
						function (first, last_) {
							return _Utils_Tuple3(first, cmds, last_);
						}));
			});
		var fold = F2(
			function (datum_, acc) {
				var _v1 = toY(datum_);
				if (!_v1.$) {
					var y_ = _v1.a;
					if (acc.b) {
						var latest = acc.a;
						var rest = acc.b;
						return A2(
							$elm$core$List$cons,
							_Utils_ap(
								latest,
								_List_fromArray(
									[
										{
										e4: toX(datum_),
										ck: y_
									}
									])),
							rest);
					} else {
						return A2(
							$elm$core$List$cons,
							_List_fromArray(
								[
									{
									e4: toX(datum_),
									ck: y_
								}
								]),
							acc);
					}
				} else {
					return A2($elm$core$List$cons, _List_Nil, acc);
				}
			});
		var points = $elm$core$List$reverse(
			A3($elm$core$List$foldl, fold, _List_Nil, data));
		var commands = function () {
			switch (method) {
				case 0:
					return $terezka$elm_charts$Internal$Interpolation$linear(points);
				case 1:
					return $terezka$elm_charts$Internal$Interpolation$monotone(points);
				default:
					return $terezka$elm_charts$Internal$Interpolation$stepped(points);
			}
		}();
		return A2(
			$elm$core$List$filterMap,
			$elm$core$Basics$identity,
			A3($elm$core$List$map2, toSets, points, commands));
	});
var $terezka$elm_charts$Internal$Svg$area = F6(
	function (plane, toX, toY2M, toY, config, data) {
		var _v0 = function () {
			var _v1 = config.cp;
			if (_v1.$ === 1) {
				return _Utils_Tuple2(
					$elm$svg$Svg$text(''),
					config.U);
			} else {
				var design = _v1.a;
				return A2($terezka$elm_charts$Internal$Svg$toPattern, config.U, design);
			}
		}();
		var patternDefs = _v0.a;
		var fill = _v0.b;
		var view = function (cmds) {
			return A4(
				$terezka$elm_charts$Internal$Svg$withAttrs,
				config.g,
				$elm$svg$Svg$path,
				_List_fromArray(
					[
						$elm$svg$Svg$Attributes$class('elm-charts__area-section'),
						$elm$svg$Svg$Attributes$fill(fill),
						$elm$svg$Svg$Attributes$fillOpacity(
						$elm$core$String$fromFloat(config.ao)),
						$elm$svg$Svg$Attributes$strokeWidth('0'),
						$elm$svg$Svg$Attributes$fillRule('evenodd'),
						$elm$svg$Svg$Attributes$d(
						A2($terezka$elm_charts$Internal$Commands$description, plane, cmds)),
						$terezka$elm_charts$Internal$Svg$withinChartArea(plane)
					]),
				_List_Nil);
		};
		var withUnder = F2(
			function (_v5, _v6) {
				var firstBottom = _v5.a;
				var cmdsBottom = _v5.b;
				var endBottom = _v5.c;
				var firstTop = _v6.a;
				var cmdsTop = _v6.b;
				var endTop = _v6.c;
				return view(
					_Utils_ap(
						_List_fromArray(
							[
								A2($terezka$elm_charts$Internal$Commands$Move, firstBottom.e4, firstBottom.ck),
								A2($terezka$elm_charts$Internal$Commands$Line, firstTop.e4, firstTop.ck)
							]),
						_Utils_ap(
							cmdsTop,
							_Utils_ap(
								_List_fromArray(
									[
										A2($terezka$elm_charts$Internal$Commands$Move, firstBottom.e4, firstBottom.ck)
									]),
								_Utils_ap(
									cmdsBottom,
									_List_fromArray(
										[
											A2($terezka$elm_charts$Internal$Commands$Line, endTop.e4, endTop.ck)
										]))))));
			});
		var withoutUnder = function (_v4) {
			var first = _v4.a;
			var cmds = _v4.b;
			var end = _v4.c;
			return view(
				_Utils_ap(
					_List_fromArray(
						[
							A2($terezka$elm_charts$Internal$Commands$Move, first.e4, 0),
							A2($terezka$elm_charts$Internal$Commands$Line, first.e4, first.ck)
						]),
					_Utils_ap(
						cmds,
						_List_fromArray(
							[
								A2($terezka$elm_charts$Internal$Commands$Line, end.e4, 0)
							]))));
		};
		if (config.ao <= 0) {
			return $elm$svg$Svg$text('');
		} else {
			var _v2 = config.ir;
			if (_v2.$ === 1) {
				return $elm$svg$Svg$text('');
			} else {
				var method = _v2.a;
				return A2(
					$elm$svg$Svg$g,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$class('elm-charts__area-sections')
						]),
					function () {
						if (toY2M.$ === 1) {
							return A2(
								$elm$core$List$cons,
								patternDefs,
								A2(
									$elm$core$List$map,
									withoutUnder,
									A4($terezka$elm_charts$Internal$Svg$toCommands, method, toX, toY, data)));
						} else {
							var toY2 = toY2M.a;
							return A2(
								$elm$core$List$cons,
								patternDefs,
								A3(
									$elm$core$List$map2,
									withUnder,
									A4($terezka$elm_charts$Internal$Svg$toCommands, method, toX, toY2, data),
									A4($terezka$elm_charts$Internal$Svg$toCommands, method, toX, toY, data)));
						}
					}());
			}
		}
	});
var $terezka$elm_charts$Internal$Svg$interpolation = F5(
	function (plane, toX, toY, config, data) {
		var view = function (_v1) {
			var first = _v1.a;
			var cmds = _v1.b;
			return A4(
				$terezka$elm_charts$Internal$Svg$withAttrs,
				config.g,
				$elm$svg$Svg$path,
				_List_fromArray(
					[
						$elm$svg$Svg$Attributes$class('elm-charts__interpolation-section'),
						$elm$svg$Svg$Attributes$fill('transparent'),
						$elm$svg$Svg$Attributes$stroke(config.U),
						$elm$svg$Svg$Attributes$strokeDasharray(
						A2(
							$elm$core$String$join,
							' ',
							A2($elm$core$List$map, $elm$core$String$fromFloat, config.bZ))),
						$elm$svg$Svg$Attributes$strokeWidth(
						$elm$core$String$fromFloat(config.kM)),
						$elm$svg$Svg$Attributes$d(
						A2(
							$terezka$elm_charts$Internal$Commands$description,
							plane,
							A2(
								$elm$core$List$cons,
								A2($terezka$elm_charts$Internal$Commands$Move, first.e4, first.ck),
								cmds))),
						$terezka$elm_charts$Internal$Svg$withinChartArea(plane)
					]),
				_List_Nil);
		};
		var _v0 = config.ir;
		if (_v0.$ === 1) {
			return $elm$svg$Svg$text('');
		} else {
			var method = _v0.a;
			return A2(
				$elm$svg$Svg$g,
				_List_fromArray(
					[
						$elm$svg$Svg$Attributes$class('elm-charts__interpolation-sections')
					]),
				A2(
					$elm$core$List$map,
					view,
					A4($terezka$elm_charts$Internal$Svg$toCommands, method, toX, toY, data)));
		}
	});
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
var $terezka$elm_charts$Internal$Svg$toRadius = F2(
	function (size_, shape) {
		var area_ = (2 * $elm$core$Basics$pi) * size_;
		switch (shape) {
			case 0:
				return $elm$core$Basics$sqrt(area_ / $elm$core$Basics$pi);
			case 1:
				var side = $elm$core$Basics$sqrt(
					(area_ * 4) / $elm$core$Basics$sqrt(3));
				return $elm$core$Basics$sqrt(3) * side;
			case 2:
				return $elm$core$Basics$sqrt(area_) / 2;
			case 3:
				return $elm$core$Basics$sqrt(area_) / 2;
			case 4:
				return $elm$core$Basics$sqrt(area_ / 4);
			default:
				return $elm$core$Basics$sqrt(area_ / 4);
		}
	});
var $terezka$elm_charts$Internal$Produce$toDotSeries = F4(
	function (elementIndex, toX, properties, data) {
		var forEachDataPoint = F9(
			function (absoluteIndex, stackSeriesConfigIndex, lineSeriesConfigIndex, lineSeriesConfig, interpolationConfig, defaultColor, defaultOpacity, dataIndex, datum) {
				var y = A2(
					$elm$core$Maybe$withDefault,
					0,
					lineSeriesConfig.bL(datum));
				var x = toX(datum);
				var limits = {bm: x, bS: x, kQ: y, dl: y};
				var identification = {e7: absoluteIndex, dN: dataIndex, ge: elementIndex, j3: lineSeriesConfigIndex, j7: stackSeriesConfigIndex};
				var defaultAttrs = _List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$color(interpolationConfig.U),
						$terezka$elm_charts$Chart$Attributes$border(interpolationConfig.U),
						_Utils_eq(interpolationConfig.ir, $elm$core$Maybe$Nothing) ? $terezka$elm_charts$Chart$Attributes$circle : $terezka$elm_charts$Internal$Helpers$noChange
					]);
				var dotAttrs = _Utils_ap(
					defaultAttrs,
					_Utils_ap(
						lineSeriesConfig.jG,
						A2(lineSeriesConfig.e$, identification, datum)));
				var dotConfig = A2($terezka$elm_charts$Internal$Helpers$apply, dotAttrs, $terezka$elm_charts$Internal$Svg$defaultDot);
				var radius = A2(
					$elm$core$Maybe$withDefault,
					0,
					A2(
						$elm$core$Maybe$map,
						$terezka$elm_charts$Internal$Svg$toRadius(dotConfig.eL),
						dotConfig.bf));
				var tooltipTextColor = (dotConfig.U === 'white') ? ((dotConfig.K === 'white') ? interpolationConfig.U : dotConfig.K) : dotConfig.U;
				return _Utils_Tuple2(
					limits,
					F2(
						function (topLevel, localPlane) {
							var radiusY = A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianY, localPlane, radius);
							var radiusX = A2($terezka$elm_charts$Internal$Coordinates$scaleCartesianX, localPlane, radius);
							var position = {bm: x - radiusX, bS: x + radiusX, kQ: y - radiusY, dl: y + radiusY};
							return A2(
								$terezka$elm_charts$Internal$Item$Rendered,
								{
									U: tooltipTextColor,
									f6: datum,
									hb: identification,
									hi: !_Utils_eq(
										lineSeriesConfig.ch(datum),
										$elm$core$Maybe$Nothing),
									O: lineSeriesConfig.eW,
									jG: $terezka$elm_charts$Internal$Item$Dot(dotConfig),
									ko: $elm$core$Basics$identity,
									kv: lineSeriesConfig.kv(datum),
									bm: x,
									bS: x,
									ck: y
								},
								{
									E: limits,
									hm: A3($terezka$elm_charts$Internal$Coordinates$convertPos, topLevel, localPlane, limits),
									hp: localPlane,
									jx: topLevel,
									A: position,
									jA: A3($terezka$elm_charts$Internal$Coordinates$convertPos, topLevel, localPlane, position),
									aX: function (_v11) {
										var _v12 = lineSeriesConfig.ch(datum);
										if (_v12.$ === 1) {
											return $elm$svg$Svg$text('');
										} else {
											return A5(
												$terezka$elm_charts$Internal$Svg$dot,
												localPlane,
												function ($) {
													return $.e4;
												},
												function ($) {
													return $.ck;
												},
												dotConfig,
												A2($terezka$elm_charts$Internal$Coordinates$Point, x, y));
										}
									},
									ku: function (_v13) {
										return _List_fromArray(
											[
												A3(
												$terezka$elm_charts$Internal$Produce$tooltipRow,
												tooltipTextColor,
												A2($terezka$elm_charts$Internal$Produce$toDefaultName, identification, lineSeriesConfig.eW),
												lineSeriesConfig.kv(datum))
											]);
									}
								});
						}));
			});
		var forEachLine = F5(
			function (isStacked, absoluteIndex, stackSeriesConfigIndex, lineSeriesConfigIndex, lineSeriesConfig) {
				var defaultOpacity = isStacked ? 0.4 : 0;
				var absoluteIndexNew = absoluteIndex + lineSeriesConfigIndex;
				var defaultColor = $terezka$elm_charts$Internal$Helpers$toDefaultColor(absoluteIndexNew);
				var interpolationAttrs = _List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$color(defaultColor),
						$terezka$elm_charts$Chart$Attributes$opacity(defaultOpacity)
					]);
				var interpolationConfig = A2(
					$terezka$elm_charts$Internal$Helpers$apply,
					_Utils_ap(interpolationAttrs, lineSeriesConfig.hg),
					$terezka$elm_charts$Internal$Svg$defaultInterpolation);
				var viewSeries = F2(
					function (plane, dotItems) {
						var toBottom = function (datum) {
							return A3(
								$elm$core$Maybe$map2,
								F2(
									function (y, ySum) {
										return ySum - y;
									}),
								lineSeriesConfig.ch(datum),
								lineSeriesConfig.bL(datum));
						};
						return A2(
							$elm$svg$Svg$g,
							_List_fromArray(
								[
									$elm$svg$Svg$Attributes$class('elm-charts__series')
								]),
							_List_fromArray(
								[
									A6(
									$terezka$elm_charts$Internal$Svg$area,
									plane,
									toX,
									$elm$core$Maybe$Just(toBottom),
									lineSeriesConfig.bL,
									interpolationConfig,
									data),
									A5($terezka$elm_charts$Internal$Svg$interpolation, plane, toX, lineSeriesConfig.bL, interpolationConfig, data),
									A2(
									$elm$svg$Svg$g,
									_List_fromArray(
										[
											$elm$svg$Svg$Attributes$class('elm-charts__dots')
										]),
									A2($elm$core$List$map, $terezka$elm_charts$Internal$Item$render, dotItems))
								]));
					});
				var _v8 = $elm$core$List$unzip(
					A2(
						$elm$core$List$indexedMap,
						A7(forEachDataPoint, absoluteIndexNew, stackSeriesConfigIndex, lineSeriesConfigIndex, lineSeriesConfig, interpolationConfig, defaultColor, defaultOpacity),
						data));
				var limits = _v8.a;
				var toDotItems = _v8.b;
				return _Utils_Tuple2(
					limits,
					F2(
						function (topLevel, localPlane) {
							var dotItems = A2(
								$elm$core$List$map,
								function (i) {
									return A2(i, topLevel, localPlane);
								},
								toDotItems);
							return A2(
								$terezka$elm_charts$Internal$Helpers$withFirst,
								dotItems,
								F2(
									function (first, rest) {
										var groupPosition = A2($terezka$elm_charts$Internal$Coordinates$foldPosition, $terezka$elm_charts$Internal$Item$getPosition, dotItems);
										var groupLimits = A2($terezka$elm_charts$Internal$Coordinates$foldPosition, $terezka$elm_charts$Internal$Item$getLimits, dotItems);
										return A2(
											$terezka$elm_charts$Internal$Item$Rendered,
											_Utils_Tuple2(first, rest),
											{
												E: groupLimits,
												hm: A3($terezka$elm_charts$Internal$Coordinates$convertPos, topLevel, localPlane, groupLimits),
												hp: localPlane,
												jx: topLevel,
												A: groupPosition,
												jA: A3($terezka$elm_charts$Internal$Coordinates$convertPos, topLevel, localPlane, groupPosition),
												aX: function (_v9) {
													return A2(viewSeries, localPlane, dotItems);
												},
												ku: function (_v10) {
													return _List_fromArray(
														[
															A2(
															$elm$html$Html$table,
															_List_fromArray(
																[
																	A2($elm$html$Html$Attributes$style, 'margin', '0')
																]),
															A2($elm$core$List$concatMap, $terezka$elm_charts$Internal$Item$tooltip, dotItems))
														]);
												}
											});
									}));
						}));
			});
		var forEachStackSeriesConfig = F2(
			function (stackSeriesConfig, _v6) {
				var absoluteIndex = _v6.a;
				var stackSeriesConfigIndex = _v6.b;
				var _v7 = _v6.c;
				var limits = _v7.a;
				var items = _v7.b;
				var _v4 = $elm$core$List$unzip(
					function () {
						if (!stackSeriesConfig.$) {
							var lineSeriesConfig = stackSeriesConfig.a;
							return _List_fromArray(
								[
									A5(forEachLine, false, absoluteIndex, stackSeriesConfigIndex, 0, lineSeriesConfig)
								]);
						} else {
							var lineSeriesConfigs = stackSeriesConfig.a;
							return A2(
								$elm$core$List$indexedMap,
								A3(forEachLine, true, absoluteIndex, stackSeriesConfigIndex),
								lineSeriesConfigs);
						}
					}());
				var newLimits = _v4.a;
				var lineItems = _v4.b;
				return _Utils_Tuple3(
					absoluteIndex + $elm$core$List$length(lineItems),
					stackSeriesConfigIndex + 1,
					_Utils_Tuple2(
						_Utils_ap(
							limits,
							$elm$core$List$concat(newLimits)),
						F2(
							function (topLevel, localPlane) {
								return _Utils_ap(
									A2(items, topLevel, localPlane),
									A2(
										$elm$core$List$filterMap,
										$elm$core$Basics$identity,
										A2(
											$elm$core$List$map,
											function (i) {
												return A2(i, topLevel, localPlane);
											},
											lineItems)));
							})));
			});
		return function (_v2) {
			var newElementIndex = _v2.a;
			var _v3 = _v2.c;
			var limits = _v3.a;
			var items = _v3.b;
			return _Utils_Tuple3(newElementIndex, limits, items);
		}(
			A3(
				$elm$core$List$foldl,
				forEachStackSeriesConfig,
				_Utils_Tuple3(
					elementIndex,
					0,
					_Utils_Tuple2(
						_List_Nil,
						F2(
							function (_v0, _v1) {
								return _List_Nil;
							}))),
				properties));
	});
var $terezka$elm_charts$Chart$seriesMap = F4(
	function (mapData, toX, properties, data) {
		return $terezka$elm_charts$Chart$Indexed(
			F2(
				function (_v0, index) {
					var legends = A2($terezka$elm_charts$Internal$Legend$toDotLegends, index, properties);
					var _v1 = A4($terezka$elm_charts$Internal$Produce$toDotSeries, index, toX, properties, data);
					var newElementIndex = _v1.a;
					var limits = _v1.b;
					var items = _v1.c;
					var toItems = F2(
						function (topLevel, localPlane) {
							return A2(
								$elm$core$List$concatMap,
								A2(
									$elm$core$Basics$composeR,
									$terezka$elm_charts$Internal$Many$getMembers,
									$elm$core$List$map(
										$terezka$elm_charts$Internal$Item$map(mapData))),
								A2(items, topLevel, localPlane));
						});
					return _Utils_Tuple2(
						A4(
							$terezka$elm_charts$Chart$SeriesElement,
							A2($terezka$elm_charts$Internal$Coordinates$foldPosition, $elm$core$Basics$identity, limits),
							toItems,
							legends,
							F2(
								function (topLevel, p) {
									return A2(
										$elm$svg$Svg$map,
										$elm$core$Basics$never,
										A2(
											$elm$svg$Svg$g,
											_List_fromArray(
												[
													$elm$svg$Svg$Attributes$class('elm-charts__dot-series')
												]),
											A2(
												$elm$core$List$map,
												$terezka$elm_charts$Internal$Item$render,
												A2(items, topLevel, p))));
								})),
						newElementIndex);
				}));
	});
var $terezka$elm_charts$Chart$series = F3(
	function (toX, properties, data) {
		return A4($terezka$elm_charts$Chart$seriesMap, $elm$core$Basics$identity, toX, properties, data);
	});
var $author$project$DeliveredCharts$viewParetoLegend = function (barName) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('chart-legend')
			]),
		_List_fromArray(
			[
				A2($author$project$DeliveredCharts$viewLegendItem, $author$project$DeliveredCharts$paretoBarColor, barName),
				A2($author$project$DeliveredCharts$viewLegendItem, $author$project$DeliveredCharts$paretoLineColor, 'Cumulative %')
			]));
};
var $terezka$elm_charts$Chart$AxisElement = F2(
	function (a, b) {
		return {$: 4, a: a, b: b};
	});
var $elm$svg$Svg$Attributes$points = _VirtualDom_attribute('points');
var $elm$svg$Svg$polygon = $elm$svg$Svg$trustedNode('polygon');
var $terezka$elm_charts$Internal$Svg$arrow = F3(
	function (plane, config, point) {
		var points_ = '0,0 ' + ($elm$core$String$fromFloat(config.z) + (',' + ($elm$core$String$fromFloat(config.kM) + (' 0, ' + $elm$core$String$fromFloat(config.kM * 2)))));
		var commands = 'rotate(' + ($elm$core$String$fromFloat(config.w) + (') translate(0 ' + ($elm$core$String$fromFloat(-config.kM) + ') ')));
		return A2(
			$elm$svg$Svg$g,
			_List_fromArray(
				[
					$elm$svg$Svg$Attributes$class('elm-charts__arrow'),
					A6($terezka$elm_charts$Internal$Svg$position, plane, 0, point.e4, point.ck, config.m, config.n)
				]),
			_List_fromArray(
				[
					A4(
					$terezka$elm_charts$Internal$Svg$withAttrs,
					config.g,
					$elm$svg$Svg$polygon,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$fill(config.U),
							$elm$svg$Svg$Attributes$points(points_),
							$elm$svg$Svg$Attributes$transform(commands)
						]),
					_List_Nil)
				]));
	});
var $terezka$elm_charts$Internal$Svg$defaultArrow = {g: _List_Nil, U: 'rgb(210, 210, 210)', z: 7, w: 0, kM: 4, m: 0, n: 0};
var $terezka$elm_charts$Chart$Svg$arrow = F2(
	function (plane, edits) {
		return A2(
			$terezka$elm_charts$Internal$Svg$arrow,
			plane,
			A2($terezka$elm_charts$Internal$Helpers$apply, edits, $terezka$elm_charts$Internal$Svg$defaultArrow));
	});
var $terezka$elm_charts$Chart$Attributes$y2 = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{
				dl: $elm$core$Maybe$Just(v)
			});
	};
};
var $terezka$elm_charts$Chart$yAxis = function (edits) {
	var config = A2(
		$terezka$elm_charts$Internal$Helpers$apply,
		edits,
		{a2: true, g: _List_Nil, U: '', E: _List_Nil, v: $terezka$elm_charts$Chart$Attributes$zero, kM: 1});
	var addTickValues = F2(
		function (p, ts) {
			return _Utils_update(
				ts,
				{
					bT: A2(
						$elm$core$List$cons,
						config.v(p.e4),
						ts.bT)
				});
		});
	return A2(
		$terezka$elm_charts$Chart$AxisElement,
		addTickValues,
		function (p) {
			var yLimit = A2($terezka$elm_charts$Internal$Helpers$apply, config.E, p.ck);
			return A2(
				$elm$svg$Svg$g,
				_List_fromArray(
					[
						$elm$svg$Svg$Attributes$class('elm-charts__y-axis')
					]),
				_List_fromArray(
					[
						A2(
						$terezka$elm_charts$Chart$Svg$line,
						p,
						_List_fromArray(
							[
								$terezka$elm_charts$Chart$Attributes$color(config.U),
								$terezka$elm_charts$Chart$Attributes$width(config.kM),
								$terezka$elm_charts$Chart$Attributes$x1(
								config.v(p.e4)),
								$terezka$elm_charts$Chart$Attributes$y1(
								A2($elm$core$Basics$max, p.ck.ac, yLimit.ac)),
								$terezka$elm_charts$Chart$Attributes$y2(
								A2($elm$core$Basics$min, p.ck.ef, yLimit.ef)),
								$terezka$elm_charts$Chart$Attributes$attrs(config.g)
							])),
						config.a2 ? A3(
						$terezka$elm_charts$Chart$Svg$arrow,
						p,
						_List_fromArray(
							[
								$terezka$elm_charts$Chart$Attributes$color(config.U),
								p.ck.f ? $terezka$elm_charts$Chart$Attributes$rotate(90) : $terezka$elm_charts$Chart$Attributes$rotate(-90)
							]),
						{
							e4: config.v(p.e4),
							ck: yLimit.ef
						}) : $elm$svg$Svg$text('')
					]));
		});
};
var $author$project$DeliveredCharts$viewParetoChart = function (cfg) {
	var points = $author$project$DeliveredCharts$paretoPoints(cfg.cQ);
	var axisMax = $author$project$DeliveredCharts$axisMaxForValues(
		A2(
			$elm$core$List$map,
			function ($) {
				return $.bP;
			},
			points));
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('elm-chart-card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$h4,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-title')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(cfg.ay)
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-subtitle')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(cfg.af)
					])),
				A2(
				$terezka$elm_charts$Chart$chart,
				_List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$height(380),
						$terezka$elm_charts$Chart$Attributes$width(640),
						A2(
						$terezka$elm_charts$Chart$Events$onMouseMove,
						cfg.ae,
						$terezka$elm_charts$Chart$Events$getNearest($terezka$elm_charts$Chart$Item$bars)),
						$terezka$elm_charts$Chart$Events$onMouseLeave(
						cfg.ae(_List_Nil)),
						$terezka$elm_charts$Chart$Attributes$attrs(
						_List_fromArray(
							[
								$elm$svg$Svg$Attributes$style('overflow: visible;'),
								$elm$svg$Svg$Attributes$preserveAspectRatio('none')
							])),
						$terezka$elm_charts$Chart$Attributes$margin(
						{ds: 74, ec: 70, eE: 55, eX: 20})
					]),
				_Utils_ap(
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$yAxis(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$limits(
									_List_fromArray(
										[
											A2($terezka$elm_charts$Chart$Attributes$lowest, 0, $terezka$elm_charts$Chart$Attributes$exactly),
											A2($terezka$elm_charts$Chart$Attributes$highest, axisMax, $terezka$elm_charts$Chart$Attributes$exactly)
										]))
								])),
							$terezka$elm_charts$Chart$yLabels(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$limits(
									_List_fromArray(
										[
											A2($terezka$elm_charts$Chart$Attributes$lowest, 0, $terezka$elm_charts$Chart$Attributes$exactly),
											A2($terezka$elm_charts$Chart$Attributes$highest, axisMax, $terezka$elm_charts$Chart$Attributes$exactly)
										])),
									$terezka$elm_charts$Chart$Attributes$withGrid,
									$terezka$elm_charts$Chart$Attributes$format(
									function (v) {
										return A2($author$project$DeliveredCharts$formatValue, cfg._, v);
									})
								])),
							$terezka$elm_charts$Chart$yAxis(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$pinned(
									function ($) {
										return $.ef;
									}),
									$terezka$elm_charts$Chart$Attributes$limits(
									_List_fromArray(
										[
											A2($terezka$elm_charts$Chart$Attributes$lowest, 0, $terezka$elm_charts$Chart$Attributes$exactly),
											A2($terezka$elm_charts$Chart$Attributes$highest, axisMax, $terezka$elm_charts$Chart$Attributes$exactly)
										]))
								])),
							$terezka$elm_charts$Chart$yLabels(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$pinned(
									function ($) {
										return $.ef;
									}),
									$terezka$elm_charts$Chart$Attributes$flip,
									$terezka$elm_charts$Chart$Attributes$limits(
									_List_fromArray(
										[
											A2($terezka$elm_charts$Chart$Attributes$lowest, 0, $terezka$elm_charts$Chart$Attributes$exactly),
											A2($terezka$elm_charts$Chart$Attributes$highest, axisMax, $terezka$elm_charts$Chart$Attributes$exactly)
										])),
									$terezka$elm_charts$Chart$Attributes$amount(6),
									$terezka$elm_charts$Chart$Attributes$format(
									function (v) {
										return $elm$core$String$fromInt(
											$elm$core$Basics$round((v / axisMax) * 100)) + '%';
									})
								])),
							A3(
							$terezka$elm_charts$Chart$bars,
							_List_Nil,
							_List_fromArray(
								[
									A2(
									$terezka$elm_charts$Chart$named,
									cfg.af,
									A2(
										$terezka$elm_charts$Chart$bar,
										function ($) {
											return $.bP;
										},
										_List_fromArray(
											[
												$terezka$elm_charts$Chart$Attributes$color($author$project$DeliveredCharts$paretoBarColor)
											])))
								]),
							points),
							A2(
							$terezka$elm_charts$Chart$binLabels,
							function ($) {
								return $.bX;
							},
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$moveDown(50),
									$terezka$elm_charts$Chart$Attributes$rotate(-35),
									$terezka$elm_charts$Chart$Attributes$alignRight
								])),
							A3(
							$terezka$elm_charts$Chart$series,
							function (p) {
								return p.cA + 1;
							},
							_List_fromArray(
								[
									A3(
									$terezka$elm_charts$Chart$interpolated,
									function ($) {
										return $.cC;
									},
									_List_fromArray(
										[
											$terezka$elm_charts$Chart$Attributes$color($author$project$DeliveredCharts$paretoLineColor),
											$terezka$elm_charts$Chart$Attributes$width(2)
										]),
									_List_fromArray(
										[
											$terezka$elm_charts$Chart$Attributes$circle,
											$terezka$elm_charts$Chart$Attributes$color($author$project$DeliveredCharts$paretoLineColor),
											$terezka$elm_charts$Chart$Attributes$size(6)
										]))
								]),
							points),
							$terezka$elm_charts$Chart$dotLabels(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$moveUp(10),
									$terezka$elm_charts$Chart$Attributes$format(
									function (item) {
										return $elm$core$String$fromInt(
											$elm$core$Basics$round(
												$terezka$elm_charts$Chart$Item$getData(item).b9)) + '%';
									})
								]))
						]),
					A2(
						$elm$core$List$map,
						function (item) {
							return A4(
								$terezka$elm_charts$Chart$tooltip,
								item,
								_List_fromArray(
									[
										$terezka$elm_charts$Chart$Attributes$background('var(--chart-bg)'),
										$terezka$elm_charts$Chart$Attributes$border('var(--border)')
									]),
								_List_fromArray(
									[
										A2($elm$html$Html$Attributes$style, 'color', 'var(--chart-text)')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										A2($author$project$DeliveredCharts$paretoTooltipText, cfg._, item))
									]));
						},
						cfg.aw))),
				$author$project$DeliveredCharts$viewParetoLegend(cfg.af)
			]));
};
var $author$project$DeliveredCharts$view = F2(
	function (state, rows) {
		var entries = $author$project$DeliveredCharts$userEntries(rows);
		return $elm$core$List$isEmpty(entries) ? $elm$html$Html$text('') : A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('charts')
				]),
			_List_fromArray(
				[
					$author$project$DeliveredCharts$viewBarChart(
					{
						_: 0,
						a5: entries,
						aw: state.bV,
						aF: _List_fromArray(
							[
								{
								S: function ($) {
									return $.e9;
								},
								U: $author$project$DeliveredCharts$colorAt(0),
								O: 'Delivered Lines Added'
							},
								{
								S: function ($) {
									return $.jP;
								},
								U: $author$project$DeliveredCharts$colorAt(1),
								O: 'Delivered Lines Removed'
							}
							]),
						bh: 0,
						ay: 'Delivered Lines Added vs Removed by User',
						ae: $author$project$DeliveredCharts$OnHoverAddedRemoved,
						af: 'Lines of Code'
					}),
					$author$project$DeliveredCharts$viewBarChart(
					{
						_: 0,
						a5: entries,
						aw: state.b5,
						aF: _List_fromArray(
							[
								{
								S: function ($) {
									return $.bD;
								},
								U: $author$project$DeliveredCharts$colorAt(0),
								O: 'Delivered (Merged) PRs'
							},
								{
								S: function ($) {
									return $.bY;
								},
								U: $author$project$DeliveredCharts$colorAt(1),
								O: 'Closed PRs'
							}
							]),
						bh: 0,
						ay: 'Merged vs Closed PRs by User',
						ae: $author$project$DeliveredCharts$OnHoverMergedClosed,
						af: 'PR Count'
					}),
					$author$project$DeliveredCharts$viewParetoChart(
					{
						_: 0,
						aw: state.b_,
						cQ: A2(
							$elm$core$List$map,
							function (e) {
								return _Utils_Tuple2(e.kG, e.kw);
							},
							entries),
						ay: 'Share of Total Delivered Effort by User',
						ae: $author$project$DeliveredCharts$OnHoverDeliveredShare,
						af: 'Lines of Code'
					}),
					$author$project$DeliveredCharts$viewBarChart(
					{
						_: 0,
						a5: entries,
						aw: state.b8,
						aF: _List_fromArray(
							[
								{
								S: function ($) {
									return $.cL;
								},
								U: $author$project$DeliveredCharts$colorAt(0),
								O: 'New Lines Added'
							},
								{
								S: function ($) {
									return $.cI;
								},
								U: $author$project$DeliveredCharts$colorAt(1),
								O: 'Modified Lines Added'
							}
							]),
						bh: 1,
						ay: 'New vs Modified Lines Added by User',
						ae: $author$project$DeliveredCharts$OnHoverNewModified,
						af: 'Lines of Code'
					}),
					$author$project$DeliveredCharts$viewBarChart(
					{
						_: 1,
						a5: entries,
						aw: state.aK,
						aF: _List_fromArray(
							[
								{
								S: function ($) {
									return $.aK;
								},
								U: $author$project$DeliveredCharts$colorAt(0),
								O: 'Avg Delivered Lines/PR'
							}
							]),
						bh: 0,
						ay: 'Average Delivered Lines per PR by User',
						ae: $author$project$DeliveredCharts$OnHoverAvgPerPr,
						af: 'Lines per PR'
					}),
					$author$project$DeliveredCharts$viewBarChart(
					{
						_: 0,
						a5: entries,
						aw: state.cg,
						aF: _List_fromArray(
							[
								{
								S: function ($) {
									return $.de;
								},
								U: $author$project$DeliveredCharts$colorAt(0),
								O: 'Test Lines Added'
							},
								{
								S: function ($) {
									return $.cS;
								},
								U: $author$project$DeliveredCharts$colorAt(1),
								O: 'Production Lines Added'
							}
							]),
						bh: 1,
						ay: 'Test vs Production Lines Added by User',
						ae: $author$project$DeliveredCharts$OnHoverTestProduction,
						af: 'Lines of Code'
					}),
					$author$project$DeliveredCharts$viewParetoChart(
					{
						_: 0,
						aw: state.ci,
						cQ: A2(
							$elm$core$List$map,
							function (e) {
								return _Utils_Tuple2(e.kG, e.di);
							},
							entries),
						ay: 'Share of Total Effort (Merged + Closed) by User',
						ae: $author$project$DeliveredCharts$OnHoverTotalShare,
						af: 'Lines of Code'
					})
				]));
	});
var $author$project$MonthlyTrends$OnHover = $elm$core$Basics$identity;
var $terezka$elm_charts$Internal$Svg$Column = 1;
var $terezka$elm_charts$Chart$Attributes$column = function (config) {
	return _Utils_update(
		config,
		{$7: 1});
};
var $terezka$elm_charts$Chart$each = F2(
	function (items, func) {
		return $terezka$elm_charts$Chart$SubElements(
			F2(
				function (p, _v0) {
					return A2(
						$elm$core$List$concatMap,
						func(p),
						items);
				}));
	});
var $terezka$elm_charts$Internal$Coordinates$Axis = F8(
	function (length, marginMin, marginMax, dataMin, dataMax, min, max, flip) {
		return {f4: dataMax, f5: dataMin, f: flip, z: length, hK: marginMax, hL: marginMin, ef: max, ac: min};
	});
var $terezka$elm_charts$Internal$Svg$barLegend = F2(
	function (config, barConfig) {
		var fontStyle = function () {
			var _v0 = config.r;
			if (!_v0.$) {
				var size_ = _v0.a;
				return A2(
					$elm$html$Html$Attributes$style,
					'font-size',
					$elm$core$String$fromInt(size_) + 'px');
			} else {
				return A2($elm$html$Html$Attributes$style, '', '');
			}
		}();
		var fakePlane = {
			e4: A8($terezka$elm_charts$Internal$Coordinates$Axis, config.kM, 0, 0, 0, 10, 0, 10, false),
			ck: A8($terezka$elm_charts$Internal$Coordinates$Axis, config.d1, 0, 0, 0, 10, 0, 10, false)
		};
		return A2(
			$elm$html$Html$div,
			_Utils_ap(
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('elm-charts__legend'),
						A2($elm$html$Html$Attributes$style, 'display', 'flex'),
						A2($elm$html$Html$Attributes$style, 'align-items', 'center')
					]),
				config.b3),
			_List_fromArray(
				[
					A2(
					$elm$svg$Svg$svg,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$width(
							$elm$core$String$fromFloat(config.kM)),
							$elm$svg$Svg$Attributes$height(
							$elm$core$String$fromFloat(config.d1))
						]),
					_List_fromArray(
						[
							A3(
							$terezka$elm_charts$Internal$Svg$bar,
							fakePlane,
							barConfig,
							{bm: 0, bS: 10, kQ: 0, dl: 10})
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							fontStyle,
							A2(
							$elm$html$Html$Attributes$style,
							'margin-left',
							$elm$core$String$fromFloat(config.j6) + 'px'),
							$elm$html$Html$Attributes$class('elm-charts__legend__label')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(config.ay)
						]))
				]));
	});
var $terezka$elm_charts$Internal$Svg$defaultBarLegend = {U: '#808BAB', r: $elm$core$Maybe$Nothing, d1: 10, b3: _List_Nil, j6: 10, ay: '', kM: 10, m: 0, n: 0};
var $terezka$elm_charts$Chart$Svg$barLegend = F2(
	function (edits, barAttrs) {
		return A2(
			$terezka$elm_charts$Internal$Svg$barLegend,
			A2($terezka$elm_charts$Internal$Helpers$apply, edits, $terezka$elm_charts$Internal$Svg$defaultBarLegend),
			A2($terezka$elm_charts$Internal$Helpers$apply, barAttrs, $terezka$elm_charts$Internal$Svg$defaultBar));
	});
var $terezka$elm_charts$Internal$Svg$Row = 0;
var $terezka$elm_charts$Internal$Svg$defaultLegends = {$7: 0, o: $elm$core$Maybe$Nothing, fe: '', K: '', T: 0, b3: _List_Nil, j6: 10, m: 0, n: 0};
var $terezka$elm_charts$Internal$Svg$legendsAt = F5(
	function (plane, x, y, config, children) {
		var otherAttrs = _List_fromArray(
			[
				$elm$html$Html$Attributes$class('elm-charts__legends'),
				A2($elm$html$Html$Attributes$style, 'background', config.fe),
				A2($elm$html$Html$Attributes$style, 'border-color', config.K),
				A2(
				$elm$html$Html$Attributes$style,
				'border-width',
				$elm$core$String$fromFloat(config.T) + 'px'),
				A2($elm$html$Html$Attributes$style, 'border-style', 'solid')
			]);
		var anchorAttrs = function () {
			var _v2 = config.o;
			if (_v2.$ === 1) {
				return _List_fromArray(
					[
						A2($elm$html$Html$Attributes$style, 'transform', 'translate(-0%, 0%)')
					]);
			} else {
				switch (_v2.a) {
					case 0:
						var _v3 = _v2.a;
						return _List_fromArray(
							[
								A2($elm$html$Html$Attributes$style, 'transform', 'translate(-100%, 0%)')
							]);
					case 1:
						var _v4 = _v2.a;
						return _List_fromArray(
							[
								A2($elm$html$Html$Attributes$style, 'transform', 'translate(-0%, 0%)')
							]);
					default:
						var _v5 = _v2.a;
						return _List_fromArray(
							[
								A2($elm$html$Html$Attributes$style, 'transform', 'translate(-50%, 0%)')
							]);
				}
			}
		}();
		var _v0 = function () {
			var _v1 = config.$7;
			if (!_v1) {
				return _Utils_Tuple2(
					_List_fromArray(
						[
							A2($elm$html$Html$Attributes$style, 'display', 'flex'),
							A2($elm$html$Html$Attributes$style, 'align-items', 'center')
						]),
					'right');
			} else {
				return _Utils_Tuple2(
					_List_fromArray(
						[
							A2($elm$html$Html$Attributes$style, 'display', 'flex'),
							A2($elm$html$Html$Attributes$style, 'flex-direction', 'column'),
							A2($elm$html$Html$Attributes$style, 'align-items', 'baseline')
						]),
					'bottom');
			}
		}();
		var alignmentAttrs = _v0.a;
		var direction = _v0.b;
		var paddingStyle = ' .elm-charts__legends .elm-charts__legend {\n              margin-' + (direction + (':' + ($elm$core$String$fromFloat(config.j6) + ('px;\n            }\n\n            .elm-charts__legends .elm-charts__legend:last-child {\n              margin-' + (direction + ': 0px;\n            }\n        ')))));
		return A7(
			$terezka$elm_charts$Internal$Svg$positionHtml,
			plane,
			x,
			y,
			config.m,
			-config.n,
			_Utils_ap(
				anchorAttrs,
				_Utils_ap(
					alignmentAttrs,
					_Utils_ap(otherAttrs, config.b3))),
			A2(
				$elm$core$List$cons,
				A3(
					$elm$html$Html$node,
					'style',
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(paddingStyle)
						])),
				children));
	});
var $terezka$elm_charts$Chart$Svg$legendsAt = F4(
	function (plane, x, y, edits) {
		return A4(
			$terezka$elm_charts$Internal$Svg$legendsAt,
			plane,
			x,
			y,
			A2($terezka$elm_charts$Internal$Helpers$apply, edits, $terezka$elm_charts$Internal$Svg$defaultLegends));
	});
var $terezka$elm_charts$Internal$Svg$defaultLineLegend = {U: '#808BAB', r: $elm$core$Maybe$Nothing, d1: 16, b3: _List_Nil, j6: 10, ay: '', kM: 30, m: 0, n: 0};
var $terezka$elm_charts$Internal$Svg$Point = F2(
	function (x, y) {
		return {e4: x, ck: y};
	});
var $terezka$elm_charts$Internal$Svg$lineLegend = F3(
	function (config, interConfig, dotConfig) {
		var topMargin = function () {
			var _v1 = dotConfig.bf;
			if (!_v1.$) {
				var shape = _v1.a;
				return A2($terezka$elm_charts$Internal$Svg$toRadius, dotConfig.eL, shape);
			} else {
				return 0;
			}
		}();
		var fontStyle = function () {
			var _v0 = config.r;
			if (!_v0.$) {
				var size_ = _v0.a;
				return A2(
					$elm$html$Html$Attributes$style,
					'font-size',
					$elm$core$String$fromInt(size_) + 'px');
			} else {
				return A2($elm$html$Html$Attributes$style, '', '');
			}
		}();
		var fakePlane = {
			e4: A8($terezka$elm_charts$Internal$Coordinates$Axis, config.kM, 0, 0, 0, 10, 0, 10, false),
			ck: A8($terezka$elm_charts$Internal$Coordinates$Axis, config.d1, 0, 0, 0, 10, 0, 10, false)
		};
		var bottomMargin = (!interConfig.ao) ? topMargin : 0;
		return A2(
			$elm$html$Html$div,
			_Utils_ap(
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('elm-charts__legend'),
						A2($elm$html$Html$Attributes$style, 'display', 'flex'),
						A2($elm$html$Html$Attributes$style, 'align-items', 'center')
					]),
				config.b3),
			_List_fromArray(
				[
					A2(
					$elm$svg$Svg$svg,
					_List_fromArray(
						[
							$elm$svg$Svg$Attributes$width(
							$elm$core$String$fromFloat(config.kM)),
							$elm$svg$Svg$Attributes$height(
							$elm$core$String$fromFloat(config.d1))
						]),
					_List_fromArray(
						[
							A5(
							$terezka$elm_charts$Internal$Svg$interpolation,
							fakePlane,
							function ($) {
								return $.e4;
							},
							A2(
								$elm$core$Basics$composeR,
								function ($) {
									return $.ck;
								},
								$elm$core$Maybe$Just),
							interConfig,
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Svg$Point, 0, 5),
									A2($terezka$elm_charts$Internal$Svg$Point, 10, 5)
								])),
							A6(
							$terezka$elm_charts$Internal$Svg$area,
							fakePlane,
							function ($) {
								return $.e4;
							},
							$elm$core$Maybe$Nothing,
							A2(
								$elm$core$Basics$composeR,
								function ($) {
									return $.ck;
								},
								$elm$core$Maybe$Just),
							interConfig,
							_List_fromArray(
								[
									A2($terezka$elm_charts$Internal$Svg$Point, 0, 5),
									A2($terezka$elm_charts$Internal$Svg$Point, 10, 5)
								])),
							A5(
							$terezka$elm_charts$Internal$Svg$dot,
							fakePlane,
							function ($) {
								return $.e4;
							},
							function ($) {
								return $.ck;
							},
							dotConfig,
							A2($terezka$elm_charts$Internal$Svg$Point, 5, 5))
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							fontStyle,
							A2(
							$elm$html$Html$Attributes$style,
							'margin-left',
							$elm$core$String$fromFloat(config.j6) + 'px'),
							$elm$html$Html$Attributes$class('elm-charts__legend__label')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(config.ay)
						]))
				]));
	});
var $terezka$elm_charts$Chart$Svg$lineLegend = F3(
	function (edits, interAttrsOrg, dotAttrsOrg) {
		var interpolationConfigOrg = A2($terezka$elm_charts$Internal$Helpers$apply, interAttrsOrg, $terezka$elm_charts$Internal$Svg$defaultInterpolation);
		var dotConfigOrg = A2($terezka$elm_charts$Internal$Helpers$apply, dotAttrsOrg, $terezka$elm_charts$Internal$Svg$defaultDot);
		var adjustWidth = function (config) {
			return _Utils_update(
				config,
				{kM: 10});
		};
		var _v0 = function () {
			var _v1 = _Utils_Tuple2(interpolationConfigOrg.ir, dotConfigOrg.bf);
			if (!_v1.a.$) {
				if (_v1.b.$ === 1) {
					var _v2 = _v1.b;
					return _Utils_Tuple3(
						dotAttrsOrg,
						interAttrsOrg,
						A2(
							$elm$core$List$cons,
							$terezka$elm_charts$Chart$Attributes$width(10),
							edits));
				} else {
					return _Utils_Tuple3(
						dotAttrsOrg,
						A2(
							$elm$core$List$cons,
							$terezka$elm_charts$Chart$Attributes$opacity(0),
							interAttrsOrg),
						edits);
				}
			} else {
				if (_v1.b.$ === 1) {
					var _v3 = _v1.a;
					var _v4 = _v1.b;
					return _Utils_Tuple3(
						A2($elm$core$List$cons, $terezka$elm_charts$Chart$Attributes$circle, dotAttrsOrg),
						A2($elm$core$List$cons, $terezka$elm_charts$Chart$Attributes$linear, interAttrsOrg),
						A2(
							$elm$core$List$cons,
							$terezka$elm_charts$Chart$Attributes$width(10),
							edits));
				} else {
					var _v5 = _v1.a;
					return _Utils_Tuple3(
						A2($elm$core$List$cons, $terezka$elm_charts$Chart$Attributes$circle, dotAttrsOrg),
						interAttrsOrg,
						A2(
							$elm$core$List$cons,
							$terezka$elm_charts$Chart$Attributes$width(10),
							edits));
				}
			}
		}();
		var dotAttrs = _v0.a;
		var interAttrs = _v0.b;
		var lineLegendAttrs = _v0.c;
		return A3(
			$terezka$elm_charts$Internal$Svg$lineLegend,
			A2($terezka$elm_charts$Internal$Helpers$apply, lineLegendAttrs, $terezka$elm_charts$Internal$Svg$defaultLineLegend),
			A2($terezka$elm_charts$Internal$Helpers$apply, interAttrs, $terezka$elm_charts$Internal$Svg$defaultInterpolation),
			A2($terezka$elm_charts$Internal$Helpers$apply, dotAttrs, $terezka$elm_charts$Internal$Svg$defaultDot));
	});
var $terezka$elm_charts$Chart$Attributes$title = function (value) {
	return function (config) {
		return _Utils_update(
			config,
			{ay: value});
	};
};
var $terezka$elm_charts$Chart$legendsAt = F4(
	function (toX, toY, attrs, children) {
		return $terezka$elm_charts$Chart$HtmlElement(
			F2(
				function (p, legends) {
					var viewLegend = function (legend) {
						if (!legend.$) {
							var name = legend.a;
							var barAttrs = legend.b;
							return A2(
								$terezka$elm_charts$Chart$Svg$barLegend,
								A2(
									$elm$core$List$cons,
									$terezka$elm_charts$Chart$Attributes$title(name),
									children),
								barAttrs);
						} else {
							var name = legend.a;
							var interAttrs = legend.b;
							var dotAttrs = legend.c;
							return A3(
								$terezka$elm_charts$Chart$Svg$lineLegend,
								A2(
									$elm$core$List$cons,
									$terezka$elm_charts$Chart$Attributes$title(name),
									children),
								interAttrs,
								dotAttrs);
						}
					};
					return A5(
						$terezka$elm_charts$Chart$Svg$legendsAt,
						p,
						toX(p.e4),
						toY(p.ck),
						attrs,
						A2($elm$core$List$map, viewLegend, legends));
				}));
	});
var $terezka$elm_charts$Chart$Attributes$moveRight = function (v) {
	return function (config) {
		return _Utils_update(
			config,
			{m: config.m + v});
	};
};
var $author$project$MonthlyTrends$viewPoints = F2(
	function (state, data) {
		return $elm$core$List$isEmpty(data) ? $elm$html$Html$text('') : A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('elm-chart-card')
				]),
			_List_fromArray(
				[
					A2(
					$terezka$elm_charts$Chart$chart,
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$Attributes$height(300),
							$terezka$elm_charts$Chart$Attributes$width(640),
							A2(
							$terezka$elm_charts$Chart$Events$onMouseMove,
							$elm$core$Basics$identity,
							$terezka$elm_charts$Chart$Events$getNearest($terezka$elm_charts$Chart$Item$bars)),
							$terezka$elm_charts$Chart$Events$onMouseLeave(_List_Nil),
							$terezka$elm_charts$Chart$Attributes$margin(
							{ds: 58, ec: 0, eE: 0, eX: 0})
						]),
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$yLabels(_List_Nil),
							A3(
							$terezka$elm_charts$Chart$bars,
							_List_Nil,
							_List_fromArray(
								[
									A2(
									$terezka$elm_charts$Chart$named,
									'Opened PRs',
									A2(
										$terezka$elm_charts$Chart$bar,
										function ($) {
											return $.cO;
										},
										_List_fromArray(
											[
												$terezka$elm_charts$Chart$Attributes$color('#4472C4')
											]))),
									A2(
									$terezka$elm_charts$Chart$named,
									'Merged PRs',
									A2(
										$terezka$elm_charts$Chart$bar,
										function ($) {
											return $.cE;
										},
										_List_fromArray(
											[
												$terezka$elm_charts$Chart$Attributes$color('#ED7D31')
											])))
								]),
							data),
							A2(
							$terezka$elm_charts$Chart$binLabels,
							function ($) {
								return $.iw;
							},
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$moveDown(34),
									$terezka$elm_charts$Chart$Attributes$rotate(-35),
									$terezka$elm_charts$Chart$Attributes$alignRight
								])),
							A4(
							$terezka$elm_charts$Chart$legendsAt,
							function ($) {
								return $.ef;
							},
							function ($) {
								return $.ef;
							},
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$column,
									$terezka$elm_charts$Chart$Attributes$alignRight,
									$terezka$elm_charts$Chart$Attributes$moveRight(20)
								]),
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$width(20)
								])),
							A2(
							$terezka$elm_charts$Chart$each,
							state.aw,
							F2(
								function (_v0, item) {
									return _List_fromArray(
										[
											A4(
											$terezka$elm_charts$Chart$tooltip,
											item,
											_List_fromArray(
												[
													$terezka$elm_charts$Chart$Attributes$background('var(--chart-bg)'),
													$terezka$elm_charts$Chart$Attributes$border('var(--border)')
												]),
											_List_fromArray(
												[
													A2($elm$html$Html$Attributes$style, 'color', 'var(--chart-text)')
												]),
											_List_Nil)
										]);
								}))
						]))
				]));
	});
var $author$project$MonthlyTrends$view = F2(
	function (state, rows) {
		return A2(
			$author$project$MonthlyTrends$viewPoints,
			state,
			$author$project$MonthlyTrends$points(rows));
	});
var $author$project$DeliveredSummaryTable$chartsSection = F3(
	function (state, chartsEnabled, rows) {
		if (!chartsEnabled) {
			return $elm$html$Html$text('');
		} else {
			var hasUserCharts = !$elm$core$List$isEmpty(
				$author$project$DeliveredSummaryTable$totalRows(rows));
			var hasMonthChart = !$elm$core$List$isEmpty(
				$author$project$MonthlyTrends$points(rows));
			return ((!hasUserCharts) && (!hasMonthChart)) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$div,
				_List_Nil,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h3,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text('Charts')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('charts')
							]),
						_Utils_ap(
							hasUserCharts ? _List_fromArray(
								[
									A2(
									$elm$html$Html$map,
									$author$project$DeliveredSummaryTable$DeliveredChartsMsg,
									A2($author$project$DeliveredCharts$view, state.bs, rows))
								]) : _List_Nil,
							hasMonthChart ? _List_fromArray(
								[
									A2(
									$elm$html$Html$h4,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('chart-title')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Opened vs Merged PRs by Month')
										])),
									A2(
									$elm$html$Html$map,
									$author$project$DeliveredSummaryTable$TrendMsg,
									A2($author$project$MonthlyTrends$view, state.bM, rows))
								]) : _List_Nil))
					]));
		}
	});
var $author$project$DeliveredSummaryTable$deliveredAdded = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					function ($) {
						return $.e9;
					})),
			row.eS));
};
var $author$project$DeliveredSummaryTable$deliveredPrs = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				function ($) {
					return $.bD;
				}),
			row.eS));
};
var $author$project$DeliveredSummaryTable$avgPerPr = function (row) {
	var prs = $author$project$DeliveredSummaryTable$deliveredPrs(row);
	return (prs > 0) ? ($author$project$DeliveredSummaryTable$deliveredAdded(row) / prs) : 0;
};
var $author$project$DeliveredSummaryTable$closedPrs = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.bY;
				},
				function ($) {
					return $.bD;
				}),
			row.eS));
};
var $author$project$DeliveredSummaryTable$deliveredNet = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					function ($) {
						return $.iW;
					})),
			row.eS));
};
var $author$project$DeliveredSummaryTable$deliveredRemoved = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					function ($) {
						return $.jP;
					})),
			row.eS));
};
var $author$project$DeliveredSummaryTable$deliveredTotalChange = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					function ($) {
						return $.kw;
					})),
			row.eS));
};
var $author$project$DeliveredSummaryTable$formatFixed = F2(
	function (decimals, v) {
		var factor = A2($elm$core$Basics$pow, 10, decimals);
		var scaled = $elm$core$Basics$round(v * factor);
		var whole = $elm$core$Basics$floor(scaled / factor);
		var fracDigits = A3(
			$elm$core$String$padLeft,
			decimals,
			'0',
			$elm$core$String$fromInt(
				$elm$core$Basics$round(scaled - (whole * factor))));
		return $elm$core$String$fromInt(whole) + ('.' + fracDigits);
	});
var $author$project$DeliveredSummaryTable$productionAdded = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.jI;
				},
				function ($) {
					return $.e9;
				}),
			row.cm.fn));
};
var $author$project$DeliveredSummaryTable$testAdded = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.kf;
				},
				function ($) {
					return $.e9;
				}),
			row.cm.fn));
};
var $author$project$DeliveredSummaryTable$grandTotalCells = function (visibleRows) {
	var prsSum = $elm$core$List$sum(
		A2($elm$core$List$map, $author$project$DeliveredSummaryTable$deliveredPrs, visibleRows));
	var addedSum = $elm$core$List$sum(
		A2($elm$core$List$map, $author$project$DeliveredSummaryTable$deliveredAdded, visibleRows));
	var avg = (prsSum > 0) ? (addedSum / prsSum) : 0;
	return _List_fromArray(
		[
			'GRAND TOTAL',
			$elm$core$String$fromInt(prsSum),
			$elm$core$String$fromInt(
			$elm$core$List$sum(
				A2($elm$core$List$map, $author$project$DeliveredSummaryTable$productionAdded, visibleRows))),
			$elm$core$String$fromInt(
			$elm$core$List$sum(
				A2($elm$core$List$map, $author$project$DeliveredSummaryTable$testAdded, visibleRows))),
			$elm$core$String$fromInt(addedSum),
			$elm$core$String$fromInt(
			$elm$core$List$sum(
				A2($elm$core$List$map, $author$project$DeliveredSummaryTable$deliveredRemoved, visibleRows))),
			$elm$core$String$fromInt(
			$elm$core$List$sum(
				A2($elm$core$List$map, $author$project$DeliveredSummaryTable$deliveredNet, visibleRows))),
			$elm$core$String$fromInt(
			$elm$core$List$sum(
				A2($elm$core$List$map, $author$project$DeliveredSummaryTable$deliveredTotalChange, visibleRows))),
			A2($author$project$DeliveredSummaryTable$formatFixed, 2, avg),
			$elm$core$String$fromInt(
			$elm$core$List$sum(
				A2($elm$core$List$map, $author$project$DeliveredSummaryTable$closedPrs, visibleRows)))
		]);
};
var $author$project$DeliveredSummaryTable$config = {
	fC: _List_fromArray(
		[
			$author$project$Table$textColumn(
			{
				al: 'User',
				ar: true,
				as: function (r) {
					return r.a7.kG;
				}
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered PRs',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$DeliveredSummaryTable$deliveredPrs, $elm$core$String$fromInt)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Production Lines Added',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$DeliveredSummaryTable$productionAdded, $elm$core$String$fromInt)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Test Lines Added',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$DeliveredSummaryTable$testAdded, $elm$core$String$fromInt)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered Lines Added',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$DeliveredSummaryTable$deliveredAdded, $elm$core$String$fromInt)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered Lines Removed',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$DeliveredSummaryTable$deliveredRemoved, $elm$core$String$fromInt)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered Lines Net',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$DeliveredSummaryTable$deliveredNet, $elm$core$String$fromInt)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered Total Change',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$DeliveredSummaryTable$deliveredTotalChange, $elm$core$String$fromInt)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Avg Delivered Lines/PR',
				ar: false,
				as: function (r) {
					return A2(
						$author$project$DeliveredSummaryTable$formatFixed,
						2,
						$author$project$DeliveredSummaryTable$avgPerPr(r));
				}
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Closed PRs',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$DeliveredSummaryTable$closedPrs, $elm$core$String$fromInt)
			})
		]),
	gL: $elm$core$Maybe$Just($author$project$DeliveredSummaryTable$grandTotalCells),
	ha: 'delivered-summary-table',
	j_: $elm$core$Basics$always($elm$core$Maybe$Nothing)
};
var $author$project$DeliveredSummaryTable$tableSection = F2(
	function (state, rows) {
		var _v0 = $author$project$DeliveredSummaryTable$totalRows(rows);
		if (!_v0.b) {
			return $elm$html$Html$text('');
		} else {
			var nonEmpty = _v0;
			return A4($author$project$Table$view, $author$project$DeliveredSummaryTable$TableMsg, $author$project$DeliveredSummaryTable$config, state.bH, nonEmpty);
		}
	});
var $author$project$DeliveredSummaryTable$view = F4(
	function (state, legendColumns, chartsEnabled, rows) {
		return A2(
			$elm$html$Html$details,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$summary,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$h2,
							_List_fromArray(
								[
									A2($elm$html$Html$Attributes$style, 'display', 'inline')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('Delivered (Merged) Summary')
								]))
						])),
					A2(
					$elm$html$Html$a,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$id('delivered-summary')
						]),
					_List_Nil),
					A2($author$project$DeliveredSummaryTable$tableSection, state, rows),
					$author$project$Legend$view(legendColumns),
					A3($author$project$DeliveredSummaryTable$chartsSection, state, chartsEnabled, rows)
				]));
	});
var $author$project$KpiStrip$card = F2(
	function (label, value) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('kpi-card')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('kpi-value')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(value)
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('kpi-label')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(label)
						]))
				]));
	});
var $author$project$KpiStrip$closedPrs = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.bY;
				},
				function ($) {
					return $.bD;
				}),
			row.eS));
};
var $author$project$KpiStrip$deliveredAdded = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					function ($) {
						return $.e9;
					})),
			row.eS));
};
var $author$project$KpiStrip$deliveredNet = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					function ($) {
						return $.iW;
					})),
			row.eS));
};
var $author$project$KpiStrip$deliveredPrs = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				function ($) {
					return $.bD;
				}),
			row.eS));
};
var $author$project$KpiStrip$deliveredRemoved = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		0,
		A2(
			$elm$core$Maybe$map,
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.f9;
				},
				A2(
					$elm$core$Basics$composeR,
					function ($) {
						return $.cD;
					},
					function ($) {
						return $.jP;
					})),
			row.eS));
};
var $author$project$KpiStrip$totalRows = function (rows) {
	return A2(
		$elm$core$List$filter,
		function (r) {
			return r.a7.j$ === 3;
		},
		rows);
};
var $author$project$KpiStrip$view = function (rows) {
	var _v0 = $author$project$KpiStrip$totalRows(rows);
	if (!_v0.b) {
		return $elm$html$Html$text('');
	} else {
		var contributors = _v0;
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('kpi-strip')
				]),
			_List_fromArray(
				[
					A2(
					$author$project$KpiStrip$card,
					'Contributors',
					$elm$core$String$fromInt(
						$elm$core$List$length(contributors))),
					A2(
					$author$project$KpiStrip$card,
					'Delivered PRs',
					$elm$core$String$fromInt(
						$elm$core$List$sum(
							A2($elm$core$List$map, $author$project$KpiStrip$deliveredPrs, contributors)))),
					A2(
					$author$project$KpiStrip$card,
					'Lines Added',
					$elm$core$String$fromInt(
						$elm$core$List$sum(
							A2($elm$core$List$map, $author$project$KpiStrip$deliveredAdded, contributors)))),
					A2(
					$author$project$KpiStrip$card,
					'Lines Removed',
					$elm$core$String$fromInt(
						$elm$core$List$sum(
							A2($elm$core$List$map, $author$project$KpiStrip$deliveredRemoved, contributors)))),
					A2(
					$author$project$KpiStrip$card,
					'Net Change',
					$elm$core$String$fromInt(
						$elm$core$List$sum(
							A2($elm$core$List$map, $author$project$KpiStrip$deliveredNet, contributors)))),
					A2(
					$author$project$KpiStrip$card,
					'Closed PRs',
					$elm$core$String$fromInt(
						$elm$core$List$sum(
							A2($elm$core$List$map, $author$project$KpiStrip$closedPrs, contributors))))
				]));
	}
};
var $author$project$LocVelocityTable$pointAt = F2(
	function (i, row) {
		return $elm$core$List$head(
			A2($elm$core$List$drop, i, row.cR));
	});
var $author$project$LocVelocityTable$bucketCellText = F3(
	function (field, i, row) {
		return A2(
			$elm$core$Maybe$withDefault,
			'0',
			A2(
				$elm$core$Maybe$map,
				A2(
					$elm$core$Basics$composeR,
					field,
					A2($elm$core$Basics$composeR, $elm$core$Basics$round, $elm$core$String$fromInt)),
				A2($author$project$LocVelocityTable$pointAt, i, row)));
	});
var $author$project$LocVelocityTable$bucketColumns = F2(
	function (i, bucket) {
		return _List_fromArray(
			[
				$author$project$Table$numericColumn(
				{
					al: bucket + ' PRs Opened',
					ar: false,
					as: A2(
						$author$project$LocVelocityTable$bucketCellText,
						function ($) {
							return $.cO;
						},
						i)
				}),
				$author$project$Table$numericColumn(
				{
					al: bucket + ' PRs Merged',
					ar: false,
					as: A2(
						$author$project$LocVelocityTable$bucketCellText,
						function ($) {
							return $.cE;
						},
						i)
				}),
				$author$project$Table$numericColumn(
				{
					al: bucket + ' Added',
					ar: false,
					as: A2(
						$author$project$LocVelocityTable$bucketCellText,
						function ($) {
							return $.e9;
						},
						i)
				}),
				$author$project$Table$numericColumn(
				{
					al: bucket + ' Removed',
					ar: false,
					as: A2(
						$author$project$LocVelocityTable$bucketCellText,
						function ($) {
							return $.jP;
						},
						i)
				})
			]);
	});
var $author$project$LocVelocityTable$buildConfig = function (buckets) {
	return {
		fC: A2(
			$elm$core$List$cons,
			$author$project$Table$textColumn(
				{
					al: 'User',
					ar: true,
					as: function ($) {
						return $.kG;
					}
				}),
			$elm$core$List$concat(
				A2($elm$core$List$indexedMap, $author$project$LocVelocityTable$bucketColumns, buckets))),
		gL: $elm$core$Maybe$Nothing,
		ha: 'loc-velocity-table',
		j_: $elm$core$Basics$always($elm$core$Maybe$Nothing)
	};
};
var $author$project$LocVelocityTable$ChartMsg = function (a) {
	return {$: 1, a: a};
};
var $author$project$LocVelocity$dedupConsecutive = function (values) {
	return $elm$core$List$reverse(
		A3(
			$elm$core$List$foldl,
			F2(
				function (v, acc) {
					if (acc.b) {
						var last = acc.a;
						return _Utils_eq(last, v) ? acc : A2($elm$core$List$cons, v, acc);
					} else {
						return _List_fromArray(
							[v]);
					}
				}),
			_List_Nil,
			values));
};
var $author$project$LocVelocity$velocityBuckets = function (rows) {
	return $author$project$LocVelocity$dedupConsecutive(
		A2(
			$elm$core$List$filterMap,
			function (r) {
				return A2(
					$elm$core$Maybe$map,
					function ($) {
						return $.fp;
					},
					r.ho);
			},
			rows));
};
var $author$project$LocVelocity$takeWhileSameBucket = F2(
	function (bucket, rows) {
		if (!rows.b) {
			return _List_Nil;
		} else {
			var r = rows.a;
			var rest = rows.b;
			return _Utils_eq(
				A2(
					$elm$core$Maybe$map,
					function ($) {
						return $.fp;
					},
					r.ho),
				$elm$core$Maybe$Just(bucket)) ? A2(
				$elm$core$List$cons,
				r,
				A2($author$project$LocVelocity$takeWhileSameBucket, bucket, rest)) : _List_Nil;
		}
	});
var $author$project$LocVelocity$velocityUsers = function (rows) {
	var velocityRows = A2(
		$elm$core$List$filter,
		function (r) {
			return r.a7.j$ === 12;
		},
		rows);
	var firstBucket = A2(
		$elm$core$Maybe$andThen,
		function (r) {
			return A2(
				$elm$core$Maybe$map,
				function ($) {
					return $.fp;
				},
				r.ho);
		},
		$elm$core$List$head(velocityRows));
	if (firstBucket.$ === 1) {
		return _List_Nil;
	} else {
		var bucket = firstBucket.a;
		return A2(
			$elm$core$List$map,
			function (r) {
				return r.a7.kG;
			},
			A2($author$project$LocVelocity$takeWhileSameBucket, bucket, velocityRows));
	}
};
var $author$project$LocVelocity$OnHoverAddedRemoved = F2(
	function (a, b) {
		return {$: 1, a: a, b: b};
	});
var $author$project$LocVelocity$OnHoverOpenedMerged = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $author$project$LocVelocity$chartColors = _List_fromArray(
	['#4472C4', '#ED7D31', '#A5A5A5', '#FFC000', '#5B9BD5', '#70AD47', '#264478', '#9E480E']);
var $author$project$LocVelocity$colorAt = function (i) {
	return A2(
		$elm$core$Maybe$withDefault,
		'#4472C4',
		$elm$core$List$head(
			A2(
				$elm$core$List$drop,
				A2(
					$elm$core$Basics$modBy,
					$elm$core$List$length($author$project$LocVelocity$chartColors),
					i),
				$author$project$LocVelocity$chartColors)));
};
var $author$project$LocVelocity$hoverFor = F2(
	function (dict, user) {
		return A2(
			$elm$core$Maybe$withDefault,
			_List_Nil,
			A2($elm$core$Dict$get, user, dict));
	});
var $author$project$LocVelocity$pointsForUser = F3(
	function (buckets, cells, user) {
		return A2(
			$elm$core$List$map,
			function (bucket) {
				var info = A2(
					$elm$core$Maybe$andThen,
					function ($) {
						return $.ho;
					},
					A2(
						$elm$core$Dict$get,
						_Utils_Tuple2(bucket, user),
						cells));
				return {
					e9: A2(
						$elm$core$Maybe$withDefault,
						0,
						A2(
							$elm$core$Maybe$map,
							A2(
								$elm$core$Basics$composeR,
								function ($) {
									return $.ed;
								},
								$elm$core$Basics$toFloat),
							info)),
					fp: bucket,
					cE: A2(
						$elm$core$Maybe$withDefault,
						0,
						A2(
							$elm$core$Maybe$map,
							A2(
								$elm$core$Basics$composeR,
								function ($) {
									return $.jK;
								},
								$elm$core$Basics$toFloat),
							info)),
					cO: A2(
						$elm$core$Maybe$withDefault,
						0,
						A2(
							$elm$core$Maybe$map,
							A2(
								$elm$core$Basics$composeR,
								function ($) {
									return $.jL;
								},
								$elm$core$Basics$toFloat),
							info)),
					jP: A2(
						$elm$core$Maybe$withDefault,
						0,
						A2(
							$elm$core$Maybe$map,
							A2(
								$elm$core$Basics$composeR,
								function ($) {
									return $.ee;
								},
								$elm$core$Basics$toFloat),
							info))
				};
			},
			buckets);
	});
var $author$project$LocVelocity$velocityCells = function (rows) {
	return $elm$core$Dict$fromList(
		A2(
			$elm$core$List$filterMap,
			function (r) {
				return A2(
					$elm$core$Maybe$map,
					function (lv) {
						return _Utils_Tuple2(
							_Utils_Tuple2(lv.fp, r.a7.kG),
							r);
					},
					r.ho);
			},
			A2(
				$elm$core$List$filter,
				function (r) {
					return r.a7.j$ === 12;
				},
				rows)));
};
var $author$project$LocVelocity$chunksOf3 = function (chars) {
	if (!chars.b) {
		return _List_Nil;
	} else {
		return A2(
			$elm$core$List$cons,
			A2($elm$core$List$take, 3, chars),
			$author$project$LocVelocity$chunksOf3(
				A2($elm$core$List$drop, 3, chars)));
	}
};
var $author$project$LocVelocity$groupThousands = function (digits) {
	return A2(
		$elm$core$String$join,
		',',
		$elm$core$List$reverse(
			A2(
				$elm$core$List$map,
				A2($elm$core$Basics$composeR, $elm$core$List$reverse, $elm$core$String$fromList),
				$author$project$LocVelocity$chunksOf3(
					$elm$core$String$toList(
						$elm$core$String$reverse(digits))))));
};
var $author$project$LocVelocity$formatValue = F2(
	function (decimals, v) {
		if (decimals <= 0) {
			return $author$project$LocVelocity$groupThousands(
				$elm$core$String$fromInt(
					$elm$core$Basics$abs(
						$elm$core$Basics$round(v))));
		} else {
			var factor = A2($elm$core$Basics$pow, 10, decimals);
			var scaled = $elm$core$Basics$round(v * factor);
			var whole = $elm$core$Basics$floor(scaled / factor);
			var fracDigits = A3(
				$elm$core$String$padLeft,
				decimals,
				'0',
				$elm$core$String$fromInt(
					$elm$core$Basics$round(scaled - (whole * factor))));
			return $elm$core$String$fromInt(whole) + ('.' + fracDigits);
		}
	});
var $author$project$LocVelocity$tooltipText = F3(
	function (seriesList, decimals, item) {
		var name = $terezka$elm_charts$Chart$Item$getName(item);
		var datum = $terezka$elm_charts$Chart$Item$getData(item);
		var value = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				function (s) {
					return s.S(datum);
				},
				$elm$core$List$head(
					A2(
						$elm$core$List$filter,
						function (s) {
							return _Utils_eq(s.O, name);
						},
						seriesList))));
		return ($elm$core$List$length(seriesList) > 1) ? (datum.fp + (' \u2014 ' + (name + (': ' + A2($author$project$LocVelocity$formatValue, decimals, value))))) : (datum.fp + (': ' + A2($author$project$LocVelocity$formatValue, decimals, value)));
	});
var $author$project$LocVelocity$viewLegendItem = F2(
	function (color, name) {
		return A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('chart-legend-item')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('chart-legend-swatch'),
							A2($elm$html$Html$Attributes$style, 'background-color', color)
						]),
					_List_Nil),
					$elm$html$Html$text(name)
				]));
	});
var $author$project$LocVelocity$viewLegend = function (seriesList) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('chart-legend')
			]),
		A2(
			$elm$core$List$map,
			function (s) {
				return A2($author$project$LocVelocity$viewLegendItem, s.U, s.O);
			},
			seriesList));
};
var $author$project$LocVelocity$viewBarChart = function (cfg) {
	var properties = A2(
		$elm$core$List$map,
		function (s) {
			return A2(
				$terezka$elm_charts$Chart$named,
				s.O,
				A2(
					$terezka$elm_charts$Chart$bar,
					s.S,
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$Attributes$color(s.U)
						])));
		},
		cfg.aF);
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('elm-chart-card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$h4,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-title')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(cfg.ay)
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-subtitle')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(cfg.af)
					])),
				A2(
				$terezka$elm_charts$Chart$chart,
				_List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$height(380),
						$terezka$elm_charts$Chart$Attributes$width(640),
						A2(
						$terezka$elm_charts$Chart$Events$onMouseMove,
						cfg.ae,
						$terezka$elm_charts$Chart$Events$getNearest($terezka$elm_charts$Chart$Item$bars)),
						$terezka$elm_charts$Chart$Events$onMouseLeave(
						cfg.ae(_List_Nil)),
						$terezka$elm_charts$Chart$Attributes$attrs(
						_List_fromArray(
							[
								$elm$svg$Svg$Attributes$style('overflow: visible;'),
								$elm$svg$Svg$Attributes$preserveAspectRatio('none')
							])),
						$terezka$elm_charts$Chart$Attributes$margin(
						{ds: 58, ec: 70, eE: 0, eX: 20})
					]),
				_Utils_ap(
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$yLabels(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$withGrid,
									$terezka$elm_charts$Chart$Attributes$format(
									function (v) {
										return A2($author$project$LocVelocity$formatValue, cfg._, v);
									})
								])),
							A3($terezka$elm_charts$Chart$bars, _List_Nil, properties, cfg.cR),
							A2(
							$terezka$elm_charts$Chart$binLabels,
							function ($) {
								return $.fp;
							},
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$moveDown(34),
									$terezka$elm_charts$Chart$Attributes$rotate(-35),
									$terezka$elm_charts$Chart$Attributes$alignRight
								]))
						]),
					A2(
						$elm$core$List$map,
						function (item) {
							return A4(
								$terezka$elm_charts$Chart$tooltip,
								item,
								_List_fromArray(
									[
										$terezka$elm_charts$Chart$Attributes$background('var(--chart-bg)'),
										$terezka$elm_charts$Chart$Attributes$border('var(--border)')
									]),
								_List_fromArray(
									[
										A2($elm$html$Html$Attributes$style, 'color', 'var(--chart-text)')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										A3($author$project$LocVelocity$tooltipText, cfg.aF, cfg._, item))
									]));
						},
						cfg.aw))),
				$author$project$LocVelocity$viewLegend(cfg.aF)
			]));
};
var $author$project$LocVelocity$view = F2(
	function (state, rows) {
		var users = $author$project$LocVelocity$velocityUsers(rows);
		var buckets = $author$project$LocVelocity$velocityBuckets(rows);
		if (($elm$core$List$length(buckets) < 2) || $elm$core$List$isEmpty(users)) {
			return $elm$html$Html$text('');
		} else {
			var cells = $author$project$LocVelocity$velocityCells(rows);
			return A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('charts')
					]),
				A2(
					$elm$core$List$concatMap,
					function (user) {
						var points = A3($author$project$LocVelocity$pointsForUser, buckets, cells, user);
						return _List_fromArray(
							[
								$author$project$LocVelocity$viewBarChart(
								{
									_: 0,
									aw: A2($author$project$LocVelocity$hoverFor, state.bB, user),
									cR: points,
									aF: _List_fromArray(
										[
											{
											S: function ($) {
												return $.cO;
											},
											U: $author$project$LocVelocity$colorAt(0),
											O: 'Opened'
										},
											{
											S: function ($) {
												return $.cE;
											},
											U: $author$project$LocVelocity$colorAt(1),
											O: 'Merged'
										}
										]),
									ay: 'PRs Opened & Merged by User per Bucket - ' + user,
									ae: $author$project$LocVelocity$OnHoverOpenedMerged(user),
									af: 'PR Count'
								}),
								$author$project$LocVelocity$viewBarChart(
								{
									_: 0,
									aw: A2($author$project$LocVelocity$hoverFor, state.bV, user),
									cR: points,
									aF: _List_fromArray(
										[
											{
											S: function ($) {
												return $.e9;
											},
											U: $author$project$LocVelocity$colorAt(0),
											O: 'Added'
										},
											{
											S: function ($) {
												return $.jP;
											},
											U: $author$project$LocVelocity$colorAt(1),
											O: 'Removed'
										}
										]),
									ay: 'Lines Added vs Removed by User per Bucket - ' + user,
									ae: $author$project$LocVelocity$OnHoverAddedRemoved(user),
									af: 'Lines of Code'
								})
							]);
					},
					users));
		}
	});
var $author$project$LocVelocityTable$chartsMount = F3(
	function (state, chartsEnabled, rows) {
		if (!chartsEnabled) {
			return $elm$html$Html$text('');
		} else {
			var users = $author$project$LocVelocity$velocityUsers(rows);
			var buckets = $author$project$LocVelocity$velocityBuckets(rows);
			return (($elm$core$List$length(buckets) < 2) || $elm$core$List$isEmpty(users)) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$div,
				_List_Nil,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h3,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text('Charts')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('charts')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$map,
								$author$project$LocVelocityTable$ChartMsg,
								A2($author$project$LocVelocity$view, state.bq, rows))
							]))
					]));
		}
	});
var $author$project$LocVelocityTable$userRows = function (rows) {
	var cells = $author$project$LocVelocity$velocityCells(rows);
	var buckets = $author$project$LocVelocity$velocityBuckets(rows);
	return A2(
		$elm$core$List$map,
		function (user) {
			return {
				cR: A3($author$project$LocVelocity$pointsForUser, buckets, cells, user),
				kG: user
			};
		},
		$author$project$LocVelocity$velocityUsers(rows));
};
var $author$project$LocVelocityTable$view = F4(
	function (state, legendColumns, chartsEnabled, rows) {
		var rowsForTable = $author$project$LocVelocityTable$userRows(rows);
		var buckets = $author$project$LocVelocity$velocityBuckets(rows);
		return ($elm$core$List$isEmpty(buckets) || $elm$core$List$isEmpty(rowsForTable)) ? $elm$html$Html$text('') : A2(
			$elm$html$Html$details,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$summary,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$h2,
							_List_fromArray(
								[
									A2($elm$html$Html$Attributes$style, 'display', 'inline')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('LOC Velocity by User')
								]))
						])),
					A2(
					$elm$html$Html$a,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$id('loc-velocity')
						]),
					_List_Nil),
					A4(
					$author$project$Table$view,
					$author$project$LocVelocityTable$TableMsg,
					$author$project$LocVelocityTable$buildConfig(buckets),
					state.bH,
					rowsForTable),
					$author$project$Legend$view(legendColumns),
					A3($author$project$LocVelocityTable$chartsMount, state, chartsEnabled, rows)
				]));
	});
var $author$project$ModuleSummaryTable$cellText = function (v) {
	return A2(
		$elm$core$Maybe$withDefault,
		'N/A',
		A2($elm$core$Maybe$map, $elm$core$String$fromInt, v));
};
var $author$project$ModuleSummaryTable$isNoActivity = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		false,
		A2(
			$elm$core$Maybe$map,
			function ($) {
				return $.jg;
			},
			row.eh));
};
var $author$project$ModuleSummaryTable$statValue = F2(
	function (getter, row) {
		return $author$project$ModuleSummaryTable$isNoActivity(row) ? $elm$core$Maybe$Nothing : A2($elm$core$Maybe$map, getter, row.eh);
	});
var $author$project$ModuleSummaryTable$closedAdded = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.bY;
			},
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.cD;
				},
				function ($) {
					return $.e9;
				})),
		row);
};
var $author$project$ModuleSummaryTable$closedNet = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.bY;
			},
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.cD;
				},
				function ($) {
					return $.iW;
				})),
		row);
};
var $author$project$ModuleSummaryTable$closedPrs = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.bY;
			},
			function ($) {
				return $.bD;
			}),
		row);
};
var $author$project$ModuleSummaryTable$closedRemoved = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.bY;
			},
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.cD;
				},
				function ($) {
					return $.jP;
				})),
		row);
};
var $author$project$ModuleSummaryTable$deliveredAdded = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.f9;
			},
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.cD;
				},
				function ($) {
					return $.e9;
				})),
		row);
};
var $author$project$ModuleSummaryTable$deliveredFiles = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.f9;
			},
			function ($) {
				return $.dV;
			}),
		row);
};
var $author$project$ModuleSummaryTable$deliveredNet = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.f9;
			},
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.cD;
				},
				function ($) {
					return $.iW;
				})),
		row);
};
var $author$project$ModuleSummaryTable$deliveredPrs = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.f9;
			},
			function ($) {
				return $.bD;
			}),
		row);
};
var $author$project$ModuleSummaryTable$deliveredRemoved = function (row) {
	return A2(
		$author$project$ModuleSummaryTable$statValue,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.f9;
			},
			A2(
				$elm$core$Basics$composeR,
				function ($) {
					return $.cD;
				},
				function ($) {
					return $.jP;
				})),
		row);
};
var $author$project$ModuleSummaryTable$sumMaybe = F2(
	function (f, rows) {
		return $elm$core$List$sum(
			A2(
				$elm$core$List$map,
				A2(
					$elm$core$Basics$composeR,
					f,
					$elm$core$Maybe$withDefault(0)),
				rows));
	});
var $author$project$ModuleSummaryTable$grandTotalCells = function (visibleRows) {
	return _List_fromArray(
		[
			'GRAND TOTAL',
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$deliveredPrs, visibleRows)),
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$deliveredFiles, visibleRows)),
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$deliveredAdded, visibleRows)),
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$deliveredRemoved, visibleRows)),
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$deliveredNet, visibleRows)),
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$closedPrs, visibleRows)),
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$closedAdded, visibleRows)),
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$closedRemoved, visibleRows)),
			$elm$core$String$fromInt(
			A2($author$project$ModuleSummaryTable$sumMaybe, $author$project$ModuleSummaryTable$closedNet, visibleRows))
		]);
};
var $author$project$ModuleSummaryTable$moduleName = function (row) {
	return A2(
		$elm$core$Maybe$withDefault,
		'',
		A2(
			$elm$core$Maybe$map,
			function ($) {
				return $.eh;
			},
			row.eh));
};
var $author$project$ModuleSummaryTable$rowClass = function (row) {
	return $author$project$ModuleSummaryTable$isNoActivity(row) ? $elm$core$Maybe$Just('module-no-activity') : $elm$core$Maybe$Nothing;
};
var $author$project$ModuleSummaryTable$config = {
	fC: _List_fromArray(
		[
			$author$project$Table$textColumn(
			{al: 'Module', ar: true, as: $author$project$ModuleSummaryTable$moduleName}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered PRs',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$deliveredPrs, $author$project$ModuleSummaryTable$cellText)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered Files',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$deliveredFiles, $author$project$ModuleSummaryTable$cellText)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered Lines Added',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$deliveredAdded, $author$project$ModuleSummaryTable$cellText)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered Lines Removed',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$deliveredRemoved, $author$project$ModuleSummaryTable$cellText)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Delivered Lines Net',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$deliveredNet, $author$project$ModuleSummaryTable$cellText)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Closed PRs',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$closedPrs, $author$project$ModuleSummaryTable$cellText)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Closed Lines Added',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$closedAdded, $author$project$ModuleSummaryTable$cellText)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Closed Lines Removed',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$closedRemoved, $author$project$ModuleSummaryTable$cellText)
			}),
			$author$project$Table$numericColumn(
			{
				al: 'Closed Lines Net',
				ar: false,
				as: A2($elm$core$Basics$composeR, $author$project$ModuleSummaryTable$closedNet, $author$project$ModuleSummaryTable$cellText)
			})
		]),
	gL: $elm$core$Maybe$Just($author$project$ModuleSummaryTable$grandTotalCells),
	ha: 'module-summary-table',
	j_: $author$project$ModuleSummaryTable$rowClass
};
var $author$project$ModuleSummaryTable$moduleRows = function (rows) {
	return A2(
		$elm$core$List$filter,
		function (r) {
			return r.a7.j$ === 5;
		},
		rows);
};
var $author$project$ModuleSummaryTable$view = F3(
	function (state, legendColumns, rows) {
		var _v0 = $author$project$ModuleSummaryTable$moduleRows(rows);
		if (!_v0.b) {
			return $elm$html$Html$text('');
		} else {
			var nonEmpty = _v0;
			return A2(
				$elm$html$Html$details,
				_List_Nil,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$summary,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h2,
								_List_fromArray(
									[
										A2($elm$html$Html$Attributes$style, 'display', 'inline')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Module Summary')
									]))
							])),
						A2(
						$elm$html$Html$a,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$id('module-summary')
							]),
						_List_Nil),
						A4($author$project$Table$view, $elm$core$Basics$identity, $author$project$ModuleSummaryTable$config, state, nonEmpty),
						$author$project$Legend$view(legendColumns)
					]));
		}
	});
var $author$project$ReportRow$breakdownCell = F2(
	function (accessor, entry) {
		return A2(
			$elm$core$Maybe$withDefault,
			'',
			A2(
				$elm$core$Maybe$map,
				A2($elm$core$Basics$composeR, accessor, $elm$core$String$fromInt),
				entry.i.cm.fn));
	});
var $author$project$ReportRow$fileStatusText = function (entry) {
	return A2(
		$elm$core$Maybe$withDefault,
		'',
		A2(
			$elm$core$Maybe$map,
			function ($) {
				return $.eO;
			},
			entry.i.gp));
};
var $author$project$ReportRow$lineStatsCell = F2(
	function (accessor, entry) {
		return A2(
			$elm$core$Maybe$withDefault,
			'',
			A2(
				$elm$core$Maybe$map,
				A2($elm$core$Basics$composeR, accessor, $elm$core$String$fromInt),
				entry.i.cm.hn));
	});
var $author$project$ReportRow$mergedOnText = function (entry) {
	return ((!entry.i.a7.j$) || (entry.i.a7.j$ === 6)) ? A2(
		$elm$core$String$left,
		10,
		A2($elm$core$Maybe$withDefault, '', entry.i.a7.io)) : '';
};
var $author$project$ReportRow$prStateText = function (entry) {
	return A2($elm$core$Maybe$withDefault, '', entry.i.a7.jC);
};
var $author$project$ReportRow$serialText = function (entry) {
	return A2(
		$elm$core$Maybe$withDefault,
		'',
		A2($elm$core$Maybe$map, $elm$core$String$fromInt, entry.c4));
};
var $author$project$ReportRow$titleOrFileText = function (entry) {
	var _v0 = entry.i.a7.j$;
	switch (_v0) {
		case 1:
			return A2(
				$elm$core$Maybe$withDefault,
				'',
				A2(
					$elm$core$Maybe$map,
					function ($) {
						return $.jw;
					},
					entry.i.gp));
		case 7:
			return A2(
				$elm$core$Maybe$withDefault,
				'',
				A2(
					$elm$core$Maybe$map,
					function ($) {
						return $.jw;
					},
					entry.i.gp));
		default:
			return A2($elm$core$Maybe$withDefault, '', entry.i.a7.ay);
	}
};
var $author$project$ReportRow$formatFixed = F2(
	function (decimals, v) {
		var factor = A2($elm$core$Basics$pow, 10, decimals);
		var scaled = $elm$core$Basics$round(v * factor);
		var whole = $elm$core$Basics$floor(scaled / factor);
		var fracDigits = A3(
			$elm$core$String$padLeft,
			decimals,
			'0',
			$elm$core$String$fromInt(
				$elm$core$Basics$round(scaled - (whole * factor))));
		return $elm$core$String$fromInt(whole) + ('.' + fracDigits);
	});
var $author$project$ReportRow$weightedScoreText = F2(
	function (accessor, entry) {
		var _v0 = A2($elm$core$Maybe$andThen, accessor, entry.i.e2);
		if (!_v0.$) {
			var v = _v0.a;
			return A2($author$project$ReportRow$formatFixed, 2, v);
		} else {
			return 'N/A';
		}
	});
var $author$project$ReportRow$weightedStatusText = function (entry) {
	return A2(
		$elm$core$Maybe$withDefault,
		'',
		A2(
			$elm$core$Maybe$map,
			function ($) {
				return $.eO;
			},
			entry.i.e2));
};
var $author$project$ReportRow$columns = function (opts) {
	return _Utils_ap(
		_List_fromArray(
			[
				$author$project$Table$numericColumn(
				{al: 'S.No', ar: false, as: $author$project$ReportRow$serialText}),
				$author$project$Table$textColumn(
				{
					al: 'User',
					ar: false,
					as: function (e) {
						return e.i.a7.kG;
					}
				}),
				$author$project$Table$linkColumn(
				{
					g9: function (e) {
						return e.i.a7.jE;
					},
					al: 'Title / File',
					ar: true,
					as: $author$project$ReportRow$titleOrFileText
				})
			]),
		_Utils_ap(
			opts.hd ? _List_fromArray(
				[
					$author$project$Table$textColumn(
					{al: 'File Status', ar: false, as: $author$project$ReportRow$fileStatusText})
				]) : _List_Nil,
			_Utils_ap(
				_List_fromArray(
					[
						$author$project$Table$textColumn(
						{al: 'Merged On', ar: false, as: $author$project$ReportRow$mergedOnText}),
						$author$project$Table$textColumn(
						{al: 'PR State', ar: false, as: $author$project$ReportRow$prStateText}),
						$author$project$Table$numericColumn(
						{
							al: 'Lines Added',
							ar: false,
							as: function (e) {
								return $elm$core$String$fromInt(e.i.cm.dh.e9);
							}
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Lines Removed',
							ar: false,
							as: function (e) {
								return $elm$core$String$fromInt(e.i.cm.dh.jP);
							}
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Lines Net',
							ar: false,
							as: function (e) {
								return $elm$core$String$fromInt(e.i.cm.dh.iW);
							}
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Total Change',
							ar: false,
							as: function (e) {
								return $elm$core$String$fromInt(e.i.cm.dh.kw);
							}
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Added (New Files)',
							ar: false,
							as: $author$project$ReportRow$breakdownCell(
								A2(
									$elm$core$Basics$composeR,
									function ($) {
										return $.iX;
									},
									function ($) {
										return $.e9;
									}))
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Removed (New Files)',
							ar: false,
							as: $author$project$ReportRow$breakdownCell(
								A2(
									$elm$core$Basics$composeR,
									function ($) {
										return $.iX;
									},
									function ($) {
										return $.jP;
									}))
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Added (Modified Files)',
							ar: false,
							as: $author$project$ReportRow$breakdownCell(
								A2(
									$elm$core$Basics$composeR,
									function ($) {
										return $.iu;
									},
									function ($) {
										return $.e9;
									}))
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Removed (Modified Files)',
							ar: false,
							as: $author$project$ReportRow$breakdownCell(
								A2(
									$elm$core$Basics$composeR,
									function ($) {
										return $.iu;
									},
									function ($) {
										return $.jP;
									}))
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Added (Test)',
							ar: false,
							as: $author$project$ReportRow$breakdownCell(
								A2(
									$elm$core$Basics$composeR,
									function ($) {
										return $.kf;
									},
									function ($) {
										return $.e9;
									}))
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Removed (Test)',
							ar: false,
							as: $author$project$ReportRow$breakdownCell(
								A2(
									$elm$core$Basics$composeR,
									function ($) {
										return $.kf;
									},
									function ($) {
										return $.jP;
									}))
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Added (Production)',
							ar: false,
							as: $author$project$ReportRow$breakdownCell(
								A2(
									$elm$core$Basics$composeR,
									function ($) {
										return $.jI;
									},
									function ($) {
										return $.e9;
									}))
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Removed (Production)',
							ar: false,
							as: $author$project$ReportRow$breakdownCell(
								A2(
									$elm$core$Basics$composeR,
									function ($) {
										return $.jI;
									},
									function ($) {
										return $.jP;
									}))
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Comment Lines Added',
							ar: false,
							as: $author$project$ReportRow$lineStatsCell(
								function ($) {
									return $.fD;
								})
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Comment Lines Removed',
							ar: false,
							as: $author$project$ReportRow$lineStatsCell(
								function ($) {
									return $.fF;
								})
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Source Lines Added',
							ar: false,
							as: $author$project$ReportRow$lineStatsCell(
								function ($) {
									return $.j4;
								})
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Source Lines Removed',
							ar: false,
							as: $author$project$ReportRow$lineStatsCell(
								function ($) {
									return $.j5;
								})
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Blank Lines Added',
							ar: false,
							as: $author$project$ReportRow$lineStatsCell(
								function ($) {
									return $.fi;
								})
						}),
						$author$project$Table$numericColumn(
						{
							al: 'Blank Lines Removed',
							ar: false,
							as: $author$project$ReportRow$lineStatsCell(
								function ($) {
									return $.fj;
								})
						})
					]),
				_Utils_ap(
					opts.he ? _List_fromArray(
						[
							$author$project$Table$numericColumn(
							{
								al: 'Weighted Change Score Added',
								ar: false,
								as: $author$project$ReportRow$weightedScoreText(
									function ($) {
										return $.jy;
									})
							}),
							$author$project$Table$numericColumn(
							{
								al: 'Weighted Change Score Removed',
								ar: false,
								as: $author$project$ReportRow$weightedScoreText(
									function ($) {
										return $.jz;
									})
							}),
							$author$project$Table$textColumn(
							{al: 'Weighted Change Score Status', ar: false, as: $author$project$ReportRow$weightedStatusText})
						]) : _List_Nil,
					_List_fromArray(
						[
							$author$project$Table$textColumn(
							{
								al: 'Repo',
								ar: false,
								as: function (e) {
									return e.i.a7.jT;
								}
							})
						])))));
};
var $author$project$ReportRow$rowClass = function (entry) {
	var _v0 = entry.i.a7.j$;
	switch (_v0) {
		case 2:
			return $elm$core$Maybe$Just('subtotal');
		case 8:
			return $elm$core$Maybe$Just('subtotal');
		case 3:
			return $elm$core$Maybe$Just('total');
		case 9:
			return $elm$core$Maybe$Just('total');
		case 4:
			return $elm$core$Maybe$Just('grand-total');
		case 10:
			return $elm$core$Maybe$Just('grand-total');
		case 1:
			return $elm$core$Maybe$Just('file-row');
		case 7:
			return $elm$core$Maybe$Just('file-row');
		default:
			return $elm$core$Maybe$Nothing;
	}
};
var $author$project$OpenPrsTable$config = function (includeFileStatus) {
	return {
		fC: $author$project$ReportRow$columns(
			{hd: includeFileStatus, he: false}),
		gL: $elm$core$Maybe$Nothing,
		ha: 'open-prs-table',
		j_: $author$project$ReportRow$rowClass
	};
};
var $author$project$ReportRow$computeSerials = function (rows) {
	var step = F2(
		function (row, _v2) {
			var currentUser = _v2.a;
			var counter = _v2.b;
			var acc = _v2.c;
			var _v1 = _Utils_eq(
				currentUser,
				$elm$core$Maybe$Just(row.a7.kG)) ? _Utils_Tuple2(currentUser, counter) : _Utils_Tuple2(
				$elm$core$Maybe$Just(row.a7.kG),
				0);
			var user = _v1.a;
			var count = _v1.b;
			if ((!row.a7.j$) || (row.a7.j$ === 6)) {
				var next = count + 1;
				return _Utils_Tuple3(
					user,
					next,
					A2(
						$elm$core$List$cons,
						$elm$core$Maybe$Just(next),
						acc));
			} else {
				return _Utils_Tuple3(
					user,
					count,
					A2($elm$core$List$cons, $elm$core$Maybe$Nothing, acc));
			}
		});
	var _v0 = A3(
		$elm$core$List$foldl,
		step,
		_Utils_Tuple3($elm$core$Maybe$Nothing, 0, _List_Nil),
		rows);
	var serials = _v0.c;
	return $elm$core$List$reverse(serials);
};
var $author$project$ReportRow$entriesFor = F2(
	function (predicate, rows) {
		return A2(
			$elm$core$List$filter,
			function (e) {
				return predicate(e.i.a7.j$);
			},
			A3(
				$elm$core$List$map2,
				F2(
					function (row, serial) {
						return {i: row, c4: serial};
					}),
				rows,
				$author$project$ReportRow$computeSerials(rows)));
	});
var $author$project$OpenPrsTable$hasOpenFileRows = function (rows) {
	return A2(
		$elm$core$List$any,
		function (r) {
			return r.a7.j$ === 7;
		},
		rows);
};
var $author$project$OpenPrsTable$isOpenRowType = function (rowType) {
	switch (rowType) {
		case 6:
			return true;
		case 7:
			return true;
		case 8:
			return true;
		case 9:
			return true;
		case 10:
			return true;
		default:
			return false;
	}
};
var $author$project$OpenPrsTable$view = F2(
	function (state, rows) {
		var _v0 = A2($author$project$ReportRow$entriesFor, $author$project$OpenPrsTable$isOpenRowType, rows);
		if (!_v0.b) {
			return $elm$html$Html$text('');
		} else {
			var entries = _v0;
			return A2(
				$elm$html$Html$details,
				_List_Nil,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$summary,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h2,
								_List_fromArray(
									[
										A2($elm$html$Html$Attributes$style, 'display', 'inline')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Open/WIP PRs')
									]))
							])),
						A2(
						$elm$html$Html$a,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$id('open-prs')
							]),
						_List_Nil),
						A4(
						$author$project$Table$view,
						$elm$core$Basics$identity,
						$author$project$OpenPrsTable$config(
							$author$project$OpenPrsTable$hasOpenFileRows(rows)),
						state,
						entries)
					]));
		}
	});
var $author$project$ReportTable$config = F2(
	function (includeFileStatus, includeWeightedLoc) {
		return {
			fC: $author$project$ReportRow$columns(
				{hd: includeFileStatus, he: includeWeightedLoc}),
			gL: $elm$core$Maybe$Nothing,
			ha: 'report-table',
			j_: $author$project$ReportRow$rowClass
		};
	});
var $author$project$ReportTable$hasFileRows = function (rows) {
	return A2(
		$elm$core$List$any,
		function (r) {
			return r.a7.j$ === 1;
		},
		rows);
};
var $author$project$ReportTable$hasWeightedLocRows = function (rows) {
	return A2(
		$elm$core$List$any,
		function (r) {
			return !_Utils_eq(
				A2(
					$elm$core$Maybe$andThen,
					function ($) {
						return $.jy;
					},
					r.e2),
				$elm$core$Maybe$Nothing);
		},
		rows);
};
var $author$project$ReportTable$isReportRowType = function (rowType) {
	switch (rowType) {
		case 5:
			return false;
		case 11:
			return false;
		case 12:
			return false;
		case 13:
			return false;
		case 6:
			return false;
		case 7:
			return false;
		case 8:
			return false;
		case 9:
			return false;
		case 10:
			return false;
		default:
			return true;
	}
};
var $elm$html$Html$p = _VirtualDom_node('p');
var $author$project$Notices$paragraphs = function (lines) {
	return $elm$core$List$isEmpty(lines) ? $elm$html$Html$text('') : A2(
		$elm$html$Html$div,
		_List_Nil,
		A2(
			$elm$core$List$map,
			function (line) {
				return A2(
					$elm$html$Html$p,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(line)
						]));
			},
			lines));
};
var $author$project$ReportTable$view = F4(
	function (state, legendColumns, weightedLocNotices, rows) {
		var includeWeightedLoc = $author$project$ReportTable$hasWeightedLocRows(rows);
		var entries = A2($author$project$ReportRow$entriesFor, $author$project$ReportTable$isReportRowType, rows);
		return A2(
			$elm$html$Html$details,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$summary,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$h2,
							_List_fromArray(
								[
									A2($elm$html$Html$Attributes$style, 'display', 'inline')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('Detailed LOC Report')
								]))
						])),
					A2(
					$elm$html$Html$a,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$id('report-table')
						]),
					_List_Nil),
					A4(
					$author$project$Table$view,
					$elm$core$Basics$identity,
					A2(
						$author$project$ReportTable$config,
						$author$project$ReportTable$hasFileRows(rows),
						includeWeightedLoc),
					state,
					entries),
					$author$project$Legend$view(legendColumns),
					includeWeightedLoc ? $author$project$Notices$paragraphs(weightedLocNotices) : $elm$html$Html$text('')
				]));
	});
var $author$project$ThemeToggle$Clicked = 0;
var $author$project$ThemeToggle$label = function (state) {
	if (!state) {
		return '\uD83C\uDF19 Dark mode';
	} else {
		return '\u2600 Light mode';
	}
};
var $author$project$ThemeToggle$view = function (state) {
	return A2(
		$elm$html$Html$button,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$type_('button'),
				$elm$html$Html$Attributes$id('theme-toggle'),
				$elm$html$Html$Attributes$class('theme-toggle'),
				A2(
				$elm$html$Html$Attributes$attribute,
				'aria-pressed',
				(state === 1) ? 'true' : 'false'),
				$elm$html$Html$Events$onClick(0)
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(
				$author$project$ThemeToggle$label(state))
			]));
};
var $author$project$Churn$tocLabel = function (rows) {
	var _v0 = $author$project$Churn$churnRows(rows);
	if (!_v0.b) {
		return $elm$core$Maybe$Nothing;
	} else {
		var nonEmpty = _v0;
		return $elm$core$Maybe$Just(
			'High-Churn Files (' + ($elm$core$String$fromInt(
				$elm$core$List$length(nonEmpty)) + ' files)'));
	}
};
var $author$project$DeliveredSummaryTable$tocLabel = $elm$core$Basics$always(
	$elm$core$Maybe$Just('Delivered (Merged) Summary'));
var $author$project$LocVelocityTable$tocLabel = function (rows) {
	return ($elm$core$List$isEmpty(
		$author$project$LocVelocity$velocityBuckets(rows)) || $elm$core$List$isEmpty(
		$author$project$LocVelocityTable$userRows(rows))) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just('LOC Velocity by User');
};
var $author$project$ModuleSummaryTable$tocLabel = function (rows) {
	var _v0 = $author$project$ModuleSummaryTable$moduleRows(rows);
	if (!_v0.b) {
		return $elm$core$Maybe$Nothing;
	} else {
		return $elm$core$Maybe$Just('Module Summary');
	}
};
var $author$project$OpenPrsTable$tocLabel = function (rows) {
	var _v0 = A2($author$project$ReportRow$entriesFor, $author$project$OpenPrsTable$isOpenRowType, rows);
	if (!_v0.b) {
		return $elm$core$Maybe$Nothing;
	} else {
		return $elm$core$Maybe$Just('Open/WIP PRs');
	}
};
var $author$project$ReportTable$tocLabel = $elm$core$Basics$always(
	$elm$core$Maybe$Just('Detailed LOC Report'));
var $author$project$WeightedBreakdownTable$breakdownOf = function (row) {
	return A2(
		$elm$core$Maybe$andThen,
		function ($) {
			return $.fn;
		},
		row.e2);
};
var $author$project$WeightedBreakdownTable$rowsForState = F2(
	function (state, rows) {
		return A2(
			$elm$core$List$filter,
			function (r) {
				return (!r.a7.j$) && (_Utils_eq(
					r.a7.jC,
					$elm$core$Maybe$Just(state)) && (!_Utils_eq(
					$author$project$WeightedBreakdownTable$breakdownOf(r),
					$elm$core$Maybe$Nothing)));
			},
			rows);
	});
var $author$project$WeightedBreakdownTable$tocLabel = function (rows) {
	var merged = A2($author$project$WeightedBreakdownTable$rowsForState, 'merged', rows);
	var closed = A2($author$project$WeightedBreakdownTable$rowsForState, 'closed', rows);
	return ($elm$core$List$isEmpty(merged) && $elm$core$List$isEmpty(closed)) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(
		'Weighted Change Breakdown (' + ($elm$core$String$fromInt(
			$elm$core$List$length(merged) + $elm$core$List$length(closed)) + ' PRs)'));
};
var $author$project$Toc$entries = function (rows) {
	return A2(
		$elm$core$List$filterMap,
		$elm$core$Basics$identity,
		_List_fromArray(
			[
				A2(
				$elm$core$Maybe$map,
				$elm$core$Tuple$pair('delivered-summary'),
				$author$project$DeliveredSummaryTable$tocLabel(rows)),
				A2(
				$elm$core$Maybe$map,
				$elm$core$Tuple$pair('module-summary'),
				$author$project$ModuleSummaryTable$tocLabel(rows)),
				A2(
				$elm$core$Maybe$map,
				$elm$core$Tuple$pair('loc-velocity'),
				$author$project$LocVelocityTable$tocLabel(rows)),
				A2(
				$elm$core$Maybe$map,
				$elm$core$Tuple$pair('churn'),
				$author$project$Churn$tocLabel(rows)),
				A2(
				$elm$core$Maybe$map,
				$elm$core$Tuple$pair('weighted-breakdown'),
				$author$project$WeightedBreakdownTable$tocLabel(rows)),
				A2(
				$elm$core$Maybe$map,
				$elm$core$Tuple$pair('report-table'),
				$author$project$ReportTable$tocLabel(rows)),
				A2(
				$elm$core$Maybe$map,
				$elm$core$Tuple$pair('open-prs'),
				$author$project$OpenPrsTable$tocLabel(rows))
			]));
};
var $elm$html$Html$nav = _VirtualDom_node('nav');
var $elm$html$Html$strong = _VirtualDom_node('strong');
var $elm$html$Html$li = _VirtualDom_node('li');
var $author$project$Toc$tocItem = function (_v0) {
	var id = _v0.a;
	var label = _v0.b;
	return A2(
		$elm$html$Html$li,
		_List_Nil,
		_List_fromArray(
			[
				A2(
				$elm$html$Html$a,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$href('#' + id)
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(label)
					]))
			]));
};
var $elm$html$Html$ul = _VirtualDom_node('ul');
var $author$project$Toc$view = function (rows) {
	var toc = $author$project$Toc$entries(rows);
	return ($elm$core$List$length(toc) < 2) ? $elm$html$Html$text('') : A2(
		$elm$html$Html$div,
		_List_Nil,
		_List_fromArray(
			[
				A2(
				$elm$html$Html$nav,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('toc'),
						$elm$html$Html$Attributes$id('contents')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$strong,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text('Contents')
							])),
						A2(
						$elm$html$Html$ul,
						_List_Nil,
						A2($elm$core$List$map, $author$project$Toc$tocItem, toc))
					])),
				A2(
				$elm$html$Html$a,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('back-to-contents'),
						$elm$html$Html$Attributes$href('#contents')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('\u2191 Back to Contents')
					]))
			]));
};
var $author$project$WeightedBreakdownTable$PanelMsg = function (a) {
	return {$: 3, a: a};
};
var $author$project$Score$applyShapeComplexity = F2(
	function (w, g) {
		var plainMult = A2($elm$core$Basics$min, w.fJ, w.fH);
		var nestedMult = A2($elm$core$Basics$min, w.fI, w.fH);
		var branchMult = A2($elm$core$Basics$min, w.fG, w.fH);
		var combine = F3(
			function (plain, branch, nested) {
				return ((plain * plainMult) + (branch * branchMult)) + (nested * nestedMult);
			});
		return {
			fQ: A3(combine, g.fZ, g.fM, g.fS),
			fR: A3(combine, g.f_, g.fN, g.fT),
			f2: A3(combine, g.f$, g.fO, g.fU),
			f3: A3(combine, g.f0, g.fP, g.fV),
			gv: A3(combine, g.gE, g.gr, g.gx),
			gw: A3(combine, g.gF, g.gs, g.gy),
			gJ: A3(combine, g.gG, g.gt, g.gz),
			gK: A3(combine, g.gH, g.gu, g.gA),
			gS: A3(combine, g.g$, g.gO, g.gU),
			gT: A3(combine, g.g0, g.gP, g.gV),
			g4: A3(combine, g.g1, g.gQ, g.gW),
			g5: A3(combine, g.g2, g.gR, g.gX),
			hu: A3(combine, g.hD, g.hq, g.hw),
			hv: A3(combine, g.hE, g.hr, g.hx),
			hI: A3(combine, g.hF, g.hs, g.hy),
			hJ: A3(combine, g.hG, g.ht, g.hz),
			hQ: A3(combine, g.hZ, g.hM, g.hS),
			hR: A3(combine, g.h_, g.hN, g.hT),
			h2: A3(combine, g.h$, g.hO, g.hU),
			h3: A3(combine, g.h0, g.hP, g.hV),
			h8: A3(combine, g.ih, g.h4, g.ia),
			h9: A3(combine, g.ii, g.h5, g.ib),
			im: A3(combine, g.ij, g.h6, g.ic),
			$9: A3(combine, g.ik, g.h7, g.id),
			iC: A3(combine, g.iL, g.iy, g.iE),
			iD: A3(combine, g.iM, g.iz, g.iF),
			iQ: A3(combine, g.iN, g.iA, g.iG),
			iR: A3(combine, g.iO, g.iB, g.iH),
			i0: A3(combine, g.i9, g.iY, g.i2),
			i1: A3(combine, g.ja, g.iZ, g.i3),
			je: A3(combine, g.jb, g.i_, g.i4),
			jf: A3(combine, g.jc, g.i$, g.i5)
		};
	});
var $author$project$Score$breakdownPoints = F2(
	function (b, grid) {
		var testPoints = (((((((grid.gK * b.fq) + (grid.hJ * b.fs)) + (grid.$9 * b.fu)) + (grid.h3 * b.ft)) + (grid.g5 * b.fr)) + (grid.iR * b.fv)) + (grid.f3 * b.dt)) + (grid.jf * b.fw);
		var productionPoints = (((((((grid.gJ * b.fq) + (grid.hI * b.fs)) + (grid.im * b.fu)) + (grid.h2 * b.ft)) + (grid.g4 * b.fr)) + (grid.iQ * b.fv)) + (grid.f2 * b.dt)) + (grid.je * b.fw);
		var newPoints = (((grid.je + grid.jf) + grid.i0) + grid.i1) * b.fw;
		var movePoints = (((grid.iQ + grid.iR) + grid.iC) + grid.iD) * b.fv;
		var mediumLowPoints = (((grid.im + grid.$9) + grid.h8) + grid.h9) * b.fu;
		var mediumHighPoints = (((grid.h2 + grid.h3) + grid.hQ) + grid.hR) * b.ft;
		var lowPoints = (((grid.hI + grid.hJ) + grid.hu) + grid.hv) * b.fs;
		var highPoints = (((grid.g4 + grid.g5) + grid.gS) + grid.gT) * b.fr;
		var formattingPoints = (((grid.gJ + grid.gK) + grid.gv) + grid.gw) * b.fq;
		var docPoints = (((((((grid.gw * b.fq) + (grid.hv * b.fs)) + (grid.h9 * b.fu)) + (grid.hR * b.ft)) + (grid.gT * b.fr)) + (grid.iD * b.fv)) + (grid.fR * b.dt)) + (grid.i1 * b.fw);
		var copyPoints = (((grid.f2 + grid.f3) + grid.fQ) + grid.fR) * b.dt;
		var commentPoints = (((((((grid.gv * b.fq) + (grid.hu * b.fs)) + (grid.h8 * b.fu)) + (grid.hQ * b.ft)) + (grid.gS * b.fr)) + (grid.iC * b.fv)) + (grid.fQ * b.dt)) + (grid.i0 * b.fw);
		return {fa: ((((((formattingPoints + lowPoints) + mediumLowPoints) + mediumHighPoints) + highPoints) + movePoints) + copyPoints) + newPoints, fE: commentPoints, f1: copyPoints, gc: docPoints, gI: formattingPoints, g3: highPoints, hH: lowPoints, h1: mediumHighPoints, il: mediumLowPoints, iP: movePoints, jd: newPoints, jJ: productionPoints, kg: testPoints};
	});
var $author$project$Model$neutralContentGrid = function (b) {
	return {fW: b.fW, fX: b.fX, fY: b.fY, gB: b.gB, gC: b.gC, gD: b.gD, gY: b.gY, gZ: b.gZ, g_: b.g_, hA: b.hA, hB: b.hB, hC: b.hC, hW: b.hW, hX: b.hX, hY: b.hY, ie: b.ie, $8: b.$8, ig: b.ig, iI: b.iI, iJ: b.iJ, iK: b.iK, i6: b.i6, i7: b.i7, i8: b.i8};
};
var $author$project$Model$rawScoringGrid = function (b) {
	return {fQ: b.fQ, fR: b.fR, f2: b.f2, f3: b.f3, gv: b.gv, gw: b.gw, gJ: b.gJ, gK: b.gK, gS: b.gS, gT: b.gT, g4: b.g4, g5: b.g5, hu: b.hu, hv: b.hv, hI: b.hI, hJ: b.hJ, hQ: b.hQ, hR: b.hR, h2: b.h2, h3: b.h3, h8: b.h8, h9: b.h9, im: b.im, $9: b.$9, iC: b.iC, iD: b.iD, iQ: b.iQ, iR: b.iR, i0: b.i0, i1: b.i1, je: b.je, jf: b.jf};
};
var $author$project$Model$rawScoringGridByShape = function (b) {
	return {fM: b.fM, fN: b.fN, fO: b.fO, fP: b.fP, fS: b.fS, fT: b.fT, fU: b.fU, fV: b.fV, fZ: b.fZ, f_: b.f_, f$: b.f$, f0: b.f0, gr: b.gr, gs: b.gs, gt: b.gt, gu: b.gu, gx: b.gx, gy: b.gy, gz: b.gz, gA: b.gA, gE: b.gE, gF: b.gF, gG: b.gG, gH: b.gH, gO: b.gO, gP: b.gP, gQ: b.gQ, gR: b.gR, gU: b.gU, gV: b.gV, gW: b.gW, gX: b.gX, g$: b.g$, g0: b.g0, g1: b.g1, g2: b.g2, hq: b.hq, hr: b.hr, hs: b.hs, ht: b.ht, hw: b.hw, hx: b.hx, hy: b.hy, hz: b.hz, hD: b.hD, hE: b.hE, hF: b.hF, hG: b.hG, hM: b.hM, hN: b.hN, hO: b.hO, hP: b.hP, hS: b.hS, hT: b.hT, hU: b.hU, hV: b.hV, hZ: b.hZ, h_: b.h_, h$: b.h$, h0: b.h0, h4: b.h4, h5: b.h5, h6: b.h6, h7: b.h7, ia: b.ia, ib: b.ib, ic: b.ic, id: b.id, ih: b.ih, ii: b.ii, ij: b.ij, ik: b.ik, iy: b.iy, iz: b.iz, iA: b.iA, iB: b.iB, iE: b.iE, iF: b.iF, iG: b.iG, iH: b.iH, iL: b.iL, iM: b.iM, iN: b.iN, iO: b.iO, iY: b.iY, iZ: b.iZ, i_: b.i_, i$: b.i$, i2: b.i2, i3: b.i3, i4: b.i4, i5: b.i5, i9: b.i9, ja: b.ja, jb: b.jb, jc: b.jc};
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
				var _v0 = A5($author$project$Score$redistributeContentCell, factors.gk, factors.gl, neutralComment, neutralDoc, neutralCode);
				var comment = _v0.a;
				var doc = _v0.b;
				var code = _v0.c;
				var _v1 = A3($author$project$Score$splitCodeByExistingRatio, baseProduction, baseTest, code);
				var production = _v1.a;
				var test = _v1.b;
				return {au: comment, av: doc, jI: production, kf: test};
			});
		var copy_ = A5(bucket, base.f2, base.f3, neutral.fX, neutral.fY, neutral.fW);
		var formatting_ = A5(bucket, base.gJ, base.gK, neutral.gC, neutral.gD, neutral.gB);
		var high_ = A5(bucket, base.g4, base.g5, neutral.gZ, neutral.g_, neutral.gY);
		var low_ = A5(bucket, base.hI, base.hJ, neutral.hB, neutral.hC, neutral.hA);
		var mediumHigh_ = A5(bucket, base.h2, base.h3, neutral.hX, neutral.hY, neutral.hW);
		var mediumLow_ = A5(bucket, base.im, base.$9, neutral.$8, neutral.ig, neutral.ie);
		var move_ = A5(bucket, base.iQ, base.iR, neutral.iJ, neutral.iK, neutral.iI);
		var new_ = A5(bucket, base.je, base.jf, neutral.i7, neutral.i8, neutral.i6);
		return {fQ: copy_.au, fR: copy_.av, f2: copy_.jI, f3: copy_.kf, gv: formatting_.au, gw: formatting_.av, gJ: formatting_.jI, gK: formatting_.kf, gS: high_.au, gT: high_.av, g4: high_.jI, g5: high_.kf, hu: low_.au, hv: low_.av, hI: low_.jI, hJ: low_.kf, hQ: mediumHigh_.au, hR: mediumHigh_.av, h2: mediumHigh_.jI, h3: mediumHigh_.kf, h8: mediumLow_.au, h9: mediumLow_.av, im: mediumLow_.jI, $9: mediumLow_.kf, iC: move_.au, iD: move_.av, iQ: move_.jI, iR: move_.kf, i0: new_.au, i1: new_.av, je: new_.jI, jf: new_.kf};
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
				fa: p.fa,
				fE: p.fE,
				f1: p.f1,
				gc: p.gc,
				gI: p.gI,
				g3: p.g3,
				hH: p.hH,
				h1: p.h1,
				il: p.il,
				iP: p.iP,
				jd: p.jd,
				jJ: p.jJ * liveFactorProduction,
				kg: p.kg * liveFactorTest,
				kz: A4($author$project$Score$traceabilityPoints, breakdown.ky, breakdown.kA, liveTraceabilityWeight, liveBuckets.fv)
			});
	});
var $author$project$WeightedBreakdownTable$applyLiveWeightsToRows = F7(
	function (liveBuckets, liveComplexity, liveContentFactors, liveFactorProduction, liveFactorTest, liveTraceabilityWeight, rows) {
		return A2(
			$elm$core$List$map,
			function (row) {
				var _v0 = row.e2;
				if (_v0.$ === 1) {
					return row;
				} else {
					var info = _v0.a;
					var _v1 = info.fn;
					if (_v1.$ === 1) {
						return row;
					} else {
						var b = _v1.a;
						return _Utils_update(
							row,
							{
								e2: $elm$core$Maybe$Just(
									_Utils_update(
										info,
										{
											fn: $elm$core$Maybe$Just(
												A7($author$project$Score$applyLiveWeights, liveBuckets, liveComplexity, liveContentFactors, liveFactorProduction, liveFactorTest, liveTraceabilityWeight, b))
										}))
							});
					}
				}
			},
			rows);
	});
var $author$project$Notices$bulletSection = F2(
	function (heading, lines) {
		return $elm$core$List$isEmpty(lines) ? $elm$html$Html$text('') : A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$h4,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(heading)
						])),
					A2(
					$elm$html$Html$ul,
					_List_Nil,
					A2(
						$elm$core$List$map,
						function (line) {
							return A2(
								$elm$html$Html$li,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text(line)
									]));
						},
						lines))
				]));
	});
var $author$project$WeightedBreakdownTable$ChartMsg = function (a) {
	return {$: 2, a: a};
};
var $author$project$WeightedBreakdown$OnHoverArtifact = function (a) {
	return {$: 4, a: a};
};
var $author$project$WeightedBreakdown$OnHoverMoveLocality = function (a) {
	return {$: 3, a: a};
};
var $author$project$WeightedBreakdown$OnHoverNetDirection = function (a) {
	return {$: 1, a: a};
};
var $author$project$WeightedBreakdown$OnHoverNovelty = function (a) {
	return {$: 0, a: a};
};
var $author$project$WeightedBreakdown$OnHoverProductionVsTest = function (a) {
	return {$: 5, a: a};
};
var $author$project$WeightedBreakdown$OnHoverReuseVolume = function (a) {
	return {$: 2, a: a};
};
var $author$project$WeightedBreakdown$breakdowns = function (rows) {
	return A2(
		$elm$core$List$filterMap,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.e2;
			},
			$elm$core$Maybe$andThen(
				function ($) {
					return $.fn;
				})),
		A2(
			$elm$core$List$filter,
			function (r) {
				return (!r.a7.j$) && _Utils_eq(
					r.a7.jC,
					$elm$core$Maybe$Just('merged'));
			},
			rows));
};
var $author$project$WeightedBreakdown$chartColors = _List_fromArray(
	['#4472C4', '#ED7D31', '#A5A5A5', '#FFC000', '#5B9BD5', '#70AD47', '#264478', '#9E480E']);
var $author$project$WeightedBreakdown$colorAt = function (i) {
	return A2(
		$elm$core$Maybe$withDefault,
		'#4472C4',
		$elm$core$List$head(
			A2(
				$elm$core$List$drop,
				A2(
					$elm$core$Basics$modBy,
					$elm$core$List$length($author$project$WeightedBreakdown$chartColors),
					i),
				$author$project$WeightedBreakdown$chartColors)));
};
var $author$project$WeightedBreakdown$segment = F3(
	function (index, name, real) {
		return {
			U: $author$project$WeightedBreakdown$colorAt(index),
			O: name,
			bE: real
		};
	});
var $author$project$WeightedBreakdown$segmentsFor = function (t) {
	return {
		aI: _List_fromArray(
			[
				A3($author$project$WeightedBreakdown$segment, 0, 'Production', t.jJ),
				A3($author$project$WeightedBreakdown$segment, 1, 'Test', t.kg),
				A3($author$project$WeightedBreakdown$segment, 2, 'Comment', t.fE),
				A3($author$project$WeightedBreakdown$segment, 3, 'Doc', t.gc),
				A3($author$project$WeightedBreakdown$segment, 4, 'Traceability', t.kz)
			]),
		aR: _List_fromArray(
			[
				A3($author$project$WeightedBreakdown$segment, 0, 'Cross-PR Moved Lines', t.iT),
				A3(
				$author$project$WeightedBreakdown$segment,
				1,
				'In-PR-only Moved Lines',
				A2($elm$core$Basics$max, 0, t.iS - t.iT))
			]),
		aS: _List_fromArray(
			[
				A3($author$project$WeightedBreakdown$segment, 0, 'Added Points', t.fa),
				A3($author$project$WeightedBreakdown$segment, 1, 'Removed Points', t.jR)
			]),
		aT: _List_fromArray(
			[
				A3($author$project$WeightedBreakdown$segment, 0, 'Formatting', t.gI),
				A3($author$project$WeightedBreakdown$segment, 1, 'Low', t.hH),
				A3($author$project$WeightedBreakdown$segment, 2, 'Medium-Low', t.il),
				A3($author$project$WeightedBreakdown$segment, 3, 'Medium-High', t.h1),
				A3($author$project$WeightedBreakdown$segment, 4, 'High', t.g3),
				A3($author$project$WeightedBreakdown$segment, 5, 'Move', t.iP),
				A3($author$project$WeightedBreakdown$segment, 6, 'Copy', t.f1),
				A3($author$project$WeightedBreakdown$segment, 7, 'New', t.jd)
			]),
		aV: _List_fromArray(
			[
				A3($author$project$WeightedBreakdown$segment, 0, 'Production Points', t.jJ),
				A3($author$project$WeightedBreakdown$segment, 1, 'Test Points', t.kg)
			]),
		aY: _List_fromArray(
			[
				A3($author$project$WeightedBreakdown$segment, 0, 'Moved Lines', t.iS),
				A3($author$project$WeightedBreakdown$segment, 1, 'Copied Lines', t.fL)
			])
	};
};
var $author$project$WeightedBreakdown$addBreakdown = F2(
	function (b, t) {
		return {fa: t.fa + b.fa, fE: t.fE + b.fE, fL: t.fL + b.fL, f1: t.f1 + b.f1, gc: t.gc + b.gc, gI: t.gI + b.gI, g3: t.g3 + b.g3, hH: t.hH + b.hH, h1: t.h1 + b.h1, il: t.il + b.il, iP: t.iP + b.iP, iS: t.iS + b.iS, iT: t.iT + b.iT, jd: t.jd + b.jd, jJ: t.jJ + b.jJ, jR: t.jR + b.jR, kg: t.kg + b.kg, kz: t.kz + b.kz};
	});
var $author$project$WeightedBreakdown$zero = {fa: 0, fE: 0, fL: 0, f1: 0, gc: 0, gI: 0, g3: 0, hH: 0, h1: 0, il: 0, iP: 0, iS: 0, iT: 0, jd: 0, jJ: 0, jR: 0, kg: 0, kz: 0};
var $author$project$WeightedBreakdown$totals = A2($elm$core$List$foldl, $author$project$WeightedBreakdown$addBreakdown, $author$project$WeightedBreakdown$zero);
var $terezka$elm_charts$Chart$eachBar = function (func) {
	return $terezka$elm_charts$Chart$SubElements(
		F2(
			function (p, is) {
				return A2(
					$elm$core$List$concatMap,
					func(p),
					A2(
						$terezka$elm_charts$Chart$Item$apply,
						A2($terezka$elm_charts$Chart$Item$andThen, $terezka$elm_charts$Chart$Item$real, $terezka$elm_charts$Chart$Item$bars),
						is));
			}));
};
var $terezka$elm_charts$Chart$Item$getTop = function (p) {
	return A2(
		$elm$core$Basics$composeR,
		$terezka$elm_charts$Internal$Item$getPositionIn(p),
		$terezka$elm_charts$Internal$Coordinates$top);
};
var $terezka$elm_charts$Chart$barLabels = function (edits) {
	return $terezka$elm_charts$Chart$eachBar(
		F2(
			function (p, item) {
				var config = A2(
					$terezka$elm_charts$Internal$Helpers$apply,
					edits,
					_Utils_update(
						$terezka$elm_charts$Chart$defaultLabel,
						{A: $terezka$elm_charts$Chart$Item$getTop}));
				var text = function () {
					var _v1 = config.M;
					if (!_v1.$) {
						var formatting = _v1.a;
						return formatting(item);
					} else {
						return $elm$core$String$fromFloat(
							$terezka$elm_charts$Chart$Item$getY(item));
					}
				}();
				return _List_fromArray(
					[
						$terezka$elm_charts$Chart$svg(
						function (_v0) {
							return A4(
								$terezka$elm_charts$Internal$Svg$label,
								p,
								$terezka$elm_charts$Chart$toLabelFromItemLabel(config),
								_List_fromArray(
									[
										$elm$svg$Svg$text(text)
									]),
								A2(config.A, p, item));
						})
					]);
			}));
};
var $author$project$WeightedBreakdown$slotAccessors = _List_fromArray(
	[
		function ($) {
		return $.cX;
	},
		function ($) {
		return $.cY;
	},
		function ($) {
		return $.cZ;
	},
		function ($) {
		return $.c_;
	},
		function ($) {
		return $.c$;
	},
		function ($) {
		return $.c0;
	},
		function ($) {
		return $.c1;
	},
		function ($) {
		return $.c2;
	}
	]);
var $author$project$WeightedBreakdown$barProperties = function (segments_) {
	return A3(
		$elm$core$List$map2,
		F2(
			function (acc, seg_) {
				return A2(
					$terezka$elm_charts$Chart$named,
					seg_.O,
					A2(
						$terezka$elm_charts$Chart$bar,
						acc,
						_List_fromArray(
							[
								$terezka$elm_charts$Chart$Attributes$color(seg_.U)
							])));
			}),
		$author$project$WeightedBreakdown$slotAccessors,
		segments_);
};
var $author$project$WeightedBreakdown$chunksOf3 = function (chars) {
	if (!chars.b) {
		return _List_Nil;
	} else {
		return A2(
			$elm$core$List$cons,
			A2($elm$core$List$take, 3, chars),
			$author$project$WeightedBreakdown$chunksOf3(
				A2($elm$core$List$drop, 3, chars)));
	}
};
var $author$project$WeightedBreakdown$groupThousands = function (digits) {
	return A2(
		$elm$core$String$join,
		',',
		$elm$core$List$reverse(
			A2(
				$elm$core$List$map,
				A2($elm$core$Basics$composeR, $elm$core$List$reverse, $elm$core$String$fromList),
				$author$project$WeightedBreakdown$chunksOf3(
					$elm$core$String$toList(
						$elm$core$String$reverse(digits))))));
};
var $author$project$WeightedBreakdown$formatValue = F2(
	function (decimals, v) {
		if (decimals <= 0) {
			return $author$project$WeightedBreakdown$groupThousands(
				$elm$core$String$fromInt(
					$elm$core$Basics$abs(
						$elm$core$Basics$round(v))));
		} else {
			var factor = A2($elm$core$Basics$pow, 10, decimals);
			var scaled = $elm$core$Basics$round(v * factor);
			var whole = $elm$core$Basics$floor(scaled / factor);
			var fracDigits = A3(
				$elm$core$String$padLeft,
				decimals,
				'0',
				$elm$core$String$fromInt(
					$elm$core$Basics$round(scaled - (whole * factor))));
			return $elm$core$String$fromInt(whole) + ('.' + fracDigits);
		}
	});
var $terezka$elm_charts$Internal$Svg$Ints = {$: 1};
var $terezka$elm_charts$Chart$Attributes$ints = function (config) {
	return _Utils_update(
		config,
		{ak: $terezka$elm_charts$Internal$Svg$Ints});
};
var $author$project$WeightedBreakdown$realValueFor = F2(
	function (segments_, name) {
		return A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				function ($) {
					return $.bE;
				},
				$elm$core$List$head(
					A2(
						$elm$core$List$filter,
						function (s) {
							return _Utils_eq(s.O, name);
						},
						segments_))));
	});
var $author$project$WeightedBreakdown$tickCountFor = function (segments_) {
	return A2(
		$elm$core$Basics$max,
		1,
		$elm$core$Basics$ceiling(
			A2(
				$elm$core$Basics$logBase,
				10,
				A2(
					$elm$core$Basics$max,
					1,
					A2(
						$elm$core$Maybe$withDefault,
						1,
						$elm$core$List$maximum(
							A2(
								$elm$core$List$map,
								function ($) {
									return $.bE;
								},
								segments_)))))));
};
var $author$project$WeightedBreakdown$nthOr0 = F2(
	function (i, xs) {
		return A2(
			$elm$core$Maybe$withDefault,
			0,
			$elm$core$List$head(
				A2($elm$core$List$drop, i, xs)));
	});
var $author$project$WeightedBreakdown$plottedValue = function (v) {
	return (v <= 1) ? 0.02 : A2($elm$core$Basics$logBase, 10, v);
};
var $author$project$WeightedBreakdown$toSlots = function (segments_) {
	var vals = A2(
		$elm$core$List$map,
		A2(
			$elm$core$Basics$composeR,
			function ($) {
				return $.bE;
			},
			$author$project$WeightedBreakdown$plottedValue),
		segments_);
	return {
		cX: A2($author$project$WeightedBreakdown$nthOr0, 0, vals),
		cY: A2($author$project$WeightedBreakdown$nthOr0, 1, vals),
		cZ: A2($author$project$WeightedBreakdown$nthOr0, 2, vals),
		c_: A2($author$project$WeightedBreakdown$nthOr0, 3, vals),
		c$: A2($author$project$WeightedBreakdown$nthOr0, 4, vals),
		c0: A2($author$project$WeightedBreakdown$nthOr0, 5, vals),
		c1: A2($author$project$WeightedBreakdown$nthOr0, 6, vals),
		c2: A2($author$project$WeightedBreakdown$nthOr0, 7, vals)
	};
};
var $author$project$WeightedBreakdown$tooltipText = F3(
	function (segments_, decimals, item) {
		var name = $terezka$elm_charts$Chart$Item$getName(item);
		return 'Merged PRs — ' + (name + (': ' + A2(
			$author$project$WeightedBreakdown$formatValue,
			decimals,
			A2($author$project$WeightedBreakdown$realValueFor, segments_, name))));
	});
var $author$project$WeightedBreakdown$viewLegendItem = function (seg_) {
	return A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('chart-legend-item')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$span,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-legend-swatch'),
						A2($elm$html$Html$Attributes$style, 'background-color', seg_.U)
					]),
				_List_Nil),
				$elm$html$Html$text(seg_.O)
			]));
};
var $author$project$WeightedBreakdown$viewLegend = function (segments_) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('chart-legend')
			]),
		A2($elm$core$List$map, $author$project$WeightedBreakdown$viewLegendItem, segments_));
};
var $author$project$WeightedBreakdown$viewChart = function (cfg) {
	var tickCount = $author$project$WeightedBreakdown$tickCountFor(cfg.Z);
	var data = _List_fromArray(
		[
			$author$project$WeightedBreakdown$toSlots(cfg.Z)
		]);
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('elm-chart-card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$h4,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-title')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(cfg.ay)
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('chart-subtitle')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(cfg.af + ' (log scale)')
					])),
				A2(
				$terezka$elm_charts$Chart$chart,
				_List_fromArray(
					[
						$terezka$elm_charts$Chart$Attributes$height(380),
						$terezka$elm_charts$Chart$Attributes$width(640),
						A2(
						$terezka$elm_charts$Chart$Events$onMouseMove,
						cfg.ae,
						$terezka$elm_charts$Chart$Events$getNearest($terezka$elm_charts$Chart$Item$bars)),
						$terezka$elm_charts$Chart$Events$onMouseLeave(
						cfg.ae(_List_Nil)),
						$terezka$elm_charts$Chart$Attributes$attrs(
						_List_fromArray(
							[
								$elm$svg$Svg$Attributes$style('overflow: visible;'),
								$elm$svg$Svg$Attributes$preserveAspectRatio('none')
							])),
						$terezka$elm_charts$Chart$Attributes$margin(
						{
							ds: 0,
							ec: 70,
							eE: 0,
							eX: cfg.aC ? 70 : 20
						})
					]),
				_Utils_ap(
					_List_fromArray(
						[
							$terezka$elm_charts$Chart$yAxis(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$limits(
									_List_fromArray(
										[
											A2($terezka$elm_charts$Chart$Attributes$lowest, 0, $terezka$elm_charts$Chart$Attributes$exactly),
											A2($terezka$elm_charts$Chart$Attributes$highest, tickCount, $terezka$elm_charts$Chart$Attributes$exactly)
										]))
								])),
							$terezka$elm_charts$Chart$yLabels(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$limits(
									_List_fromArray(
										[
											A2($terezka$elm_charts$Chart$Attributes$lowest, 0, $terezka$elm_charts$Chart$Attributes$exactly),
											A2($terezka$elm_charts$Chart$Attributes$highest, tickCount, $terezka$elm_charts$Chart$Attributes$exactly)
										])),
									$terezka$elm_charts$Chart$Attributes$ints,
									$terezka$elm_charts$Chart$Attributes$amount(tickCount + 1),
									$terezka$elm_charts$Chart$Attributes$withGrid,
									$terezka$elm_charts$Chart$Attributes$format(
									function (v) {
										return (cfg.aC && _Utils_eq(v, tickCount)) ? '' : A2(
											$author$project$WeightedBreakdown$formatValue,
											cfg._,
											A2($elm$core$Basics$pow, 10, v));
									})
								])),
							A3(
							$terezka$elm_charts$Chart$bars,
							_List_Nil,
							$author$project$WeightedBreakdown$barProperties(cfg.Z),
							data),
							A2(
							$terezka$elm_charts$Chart$binLabels,
							$elm$core$Basics$always('Merged PRs'),
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$moveDown(-7)
								])),
							$terezka$elm_charts$Chart$barLabels(
							_List_fromArray(
								[
									$terezka$elm_charts$Chart$Attributes$moveUp(6),
									$terezka$elm_charts$Chart$Attributes$format(
									function (item) {
										return A2(
											$author$project$WeightedBreakdown$formatValue,
											cfg._,
											A2(
												$author$project$WeightedBreakdown$realValueFor,
												cfg.Z,
												$terezka$elm_charts$Chart$Item$getName(item)));
									})
								]))
						]),
					A2(
						$elm$core$List$map,
						function (item) {
							return A4(
								$terezka$elm_charts$Chart$tooltip,
								item,
								_List_fromArray(
									[
										$terezka$elm_charts$Chart$Attributes$background('var(--chart-bg)'),
										$terezka$elm_charts$Chart$Attributes$border('var(--border)')
									]),
								_List_fromArray(
									[
										A2($elm$html$Html$Attributes$style, 'color', 'var(--chart-text)')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										A3($author$project$WeightedBreakdown$tooltipText, cfg.Z, cfg._, item))
									]));
						},
						cfg.aw))),
				$author$project$WeightedBreakdown$viewLegend(cfg.Z)
			]));
};
var $author$project$WeightedBreakdown$view = F2(
	function (state, rows) {
		var bs = $author$project$WeightedBreakdown$breakdowns(rows);
		if ($elm$core$List$isEmpty(bs)) {
			return $elm$html$Html$text('');
		} else {
			var t = $author$project$WeightedBreakdown$totals(bs);
			var s = $author$project$WeightedBreakdown$segmentsFor(t);
			return A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('charts')
					]),
				_List_fromArray(
					[
						$author$project$WeightedBreakdown$viewChart(
						{_: 2, aC: true, aw: state.aT, Z: s.aT, ay: 'Effort by Novelty (Merged PRs)', ae: $author$project$WeightedBreakdown$OnHoverNovelty, af: 'Points'}),
						$author$project$WeightedBreakdown$viewChart(
						{_: 2, aC: true, aw: state.aS, Z: s.aS, ay: 'Net Effort Direction (Merged PRs)', ae: $author$project$WeightedBreakdown$OnHoverNetDirection, af: 'Points'}),
						$author$project$WeightedBreakdown$viewChart(
						{_: 0, aC: false, aw: state.aY, Z: s.aY, ay: 'Reuse Volume: Moved vs Copied Lines (Merged PRs)', ae: $author$project$WeightedBreakdown$OnHoverReuseVolume, af: 'Lines'}),
						$author$project$WeightedBreakdown$viewChart(
						{_: 0, aC: false, aw: state.aR, Z: s.aR, ay: 'Move Locality (Merged PRs)', ae: $author$project$WeightedBreakdown$OnHoverMoveLocality, af: 'Lines'}),
						$author$project$WeightedBreakdown$viewChart(
						{_: 2, aC: false, aw: state.aI, Z: s.aI, ay: 'Effort by Artifact Category (Merged PRs)', ae: $author$project$WeightedBreakdown$OnHoverArtifact, af: 'Points'}),
						$author$project$WeightedBreakdown$viewChart(
						{_: 2, aC: false, aw: state.aV, Z: s.aV, ay: 'Reconciliation: Production vs Test Effort (Merged PRs)', ae: $author$project$WeightedBreakdown$OnHoverProductionVsTest, af: 'Points'})
					]));
		}
	});
var $author$project$WeightedBreakdownTable$chartsMount = F3(
	function (state, chartsEnabled, merged) {
		return ((!chartsEnabled) || $elm$core$List$isEmpty(merged)) ? $elm$html$Html$text('') : A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$h3,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text('Charts')
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('charts')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$map,
							$author$project$WeightedBreakdownTable$ChartMsg,
							A2($author$project$WeightedBreakdown$view, state.bq, merged))
						]))
				]));
	});
var $author$project$WeightedBreakdownTable$formatFixed = F2(
	function (decimals, v) {
		var factor = A2($elm$core$Basics$pow, 10, decimals);
		var scaled = $elm$core$Basics$round(v * factor);
		var whole = $elm$core$Basics$floor(scaled / factor);
		var fracDigits = A3(
			$elm$core$String$padLeft,
			decimals,
			'0',
			$elm$core$String$fromInt(
				$elm$core$Basics$round(scaled - (whole * factor))));
		return $elm$core$String$fromInt(whole) + ('.' + fracDigits);
	});
var $author$project$WeightedBreakdownTable$grandTotalCells = function (visibleRows) {
	var bs = A2($elm$core$List$filterMap, $author$project$WeightedBreakdownTable$breakdownOf, visibleRows);
	var sumF = function (f) {
		return $elm$core$List$sum(
			A2($elm$core$List$map, f, bs));
	};
	var sumI = function (f) {
		return $elm$core$List$sum(
			A2($elm$core$List$map, f, bs));
	};
	var movedSum = sumI(
		function ($) {
			return $.iS;
		});
	var touchedSum = sumI(
		function ($) {
			return $.jD;
		});
	var pct = (!touchedSum) ? 0 : ((movedSum / touchedSum) * 100);
	return _List_fromArray(
		[
			'GRAND TOTAL',
			'',
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.jJ;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.kg;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.gI;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.hH;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.il;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.h1;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.g3;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.iP;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.f1;
				})),
			$elm$core$String$fromInt(movedSum),
			A2($author$project$WeightedBreakdownTable$formatFixed, 2, pct) + '%',
			$elm$core$String$fromInt(
			sumI(
				function ($) {
					return $.iT;
				})),
			$elm$core$String$fromInt(
			sumI(
				function ($) {
					return $.fL;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.jd;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.fE;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.gc;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.kz;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.fa;
				})),
			A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			sumF(
				function ($) {
					return $.jR;
				})),
			''
		]);
};
var $author$project$WeightedBreakdownTable$intText = F2(
	function (accessor, row) {
		var _v0 = $author$project$WeightedBreakdownTable$breakdownOf(row);
		if (!_v0.$) {
			var b = _v0.a;
			return $elm$core$String$fromInt(
				accessor(b));
		} else {
			return 'N/A';
		}
	});
var $author$project$WeightedBreakdownTable$movePct = function (b) {
	return (!b.jD) ? 0 : ((b.iS / b.jD) * 100);
};
var $author$project$WeightedBreakdownTable$movePctText = function (row) {
	var _v0 = $author$project$WeightedBreakdownTable$breakdownOf(row);
	if (!_v0.$) {
		var b = _v0.a;
		return A2(
			$author$project$WeightedBreakdownTable$formatFixed,
			2,
			$author$project$WeightedBreakdownTable$movePct(b)) + '%';
	} else {
		return 'N/A';
	}
};
var $author$project$WeightedBreakdownTable$pointsText = F2(
	function (accessor, row) {
		var _v0 = $author$project$WeightedBreakdownTable$breakdownOf(row);
		if (!_v0.$) {
			var b = _v0.a;
			return A2(
				$author$project$WeightedBreakdownTable$formatFixed,
				2,
				accessor(b));
		} else {
			return 'N/A';
		}
	});
var $author$project$WeightedBreakdownTable$titleText = function (row) {
	return A2($elm$core$Maybe$withDefault, '', row.a7.ay);
};
var $author$project$WeightedBreakdownTable$configFor = function (tableId) {
	return {
		fC: _List_fromArray(
			[
				$author$project$Table$linkColumn(
				{
					g9: function (row) {
						return row.a7.jE;
					},
					al: 'Title',
					ar: true,
					as: $author$project$WeightedBreakdownTable$titleText
				}),
				$author$project$Table$textColumn(
				{
					al: 'User',
					ar: false,
					as: function (r) {
						return r.a7.kG;
					}
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Production Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.jJ;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Test Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.kg;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Formatting Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.gI;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Low Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.hH;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Medium-Low Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.il;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Medium-High Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.h1;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'High Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.g3;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Move Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.iP;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Copy Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.f1;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Moved Lines',
					ar: false,
					as: $author$project$WeightedBreakdownTable$intText(
						function ($) {
							return $.iS;
						})
				}),
				$author$project$Table$numericColumn(
				{al: '% PR Moved', ar: false, as: $author$project$WeightedBreakdownTable$movePctText}),
				$author$project$Table$numericColumn(
				{
					al: 'Cross-PR Moved Lines',
					ar: false,
					as: $author$project$WeightedBreakdownTable$intText(
						function ($) {
							return $.iT;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Copied Lines',
					ar: false,
					as: $author$project$WeightedBreakdownTable$intText(
						function ($) {
							return $.fL;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'New Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.jd;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Comment Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.fE;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Doc Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.gc;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Traceability Pts',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.kz;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Added Points',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.fa;
						})
				}),
				$author$project$Table$numericColumn(
				{
					al: 'Removed Points',
					ar: false,
					as: $author$project$WeightedBreakdownTable$pointsText(
						function ($) {
							return $.jR;
						})
				}),
				$author$project$Table$textColumn(
				{
					al: 'Repo',
					ar: false,
					as: function (r) {
						return r.a7.jT;
					}
				})
			]),
		gL: $elm$core$Maybe$Just($author$project$WeightedBreakdownTable$grandTotalCells),
		ha: tableId,
		j_: $elm$core$Basics$always($elm$core$Maybe$Nothing)
	};
};
var $author$project$WeightsPanel$effectiveBuckets = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.a9);
	});
var $author$project$WeightsPanel$effectiveComplexity = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.aP);
	});
var $author$project$WeightsPanel$effectiveContentFactors = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.aQ);
	});
var $author$project$WeightsPanel$effectiveTraceabilityWeight = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.bc);
	});
var $author$project$WeightsPanel$liveComplexity = function (state) {
	return state.aP;
};
var $author$project$WeightsPanel$liveContentFactors = function (state) {
	return state.aQ;
};
var $author$project$WeightedBreakdownTable$staticReportCanRescan = false;
var $elm$html$Html$code = _VirtualDom_node('code');
var $author$project$Coefficients$f2 = $myrho$elm_round$Round$round(2);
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
				'Stacks on the bucket weight above; result capped at ' + ($author$project$Coefficients$f2(c.fH) + ('.' + (adjusted ? ' Adjusted from the report\'s own defaults via the panel above.' : '')))),
			_List_fromArray(
				['Complexity', 'Multiplier']),
			_List_fromArray(
				[
					_List_fromArray(
					[
						'Plain',
						$author$project$Coefficients$f2(c.fJ)
					]),
					_List_fromArray(
					[
						'Branching',
						$author$project$Coefficients$f2(c.fG)
					]),
					_List_fromArray(
					[
						'Nested',
						$author$project$Coefficients$f2(c.fI)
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
						$author$project$Coefficients$f2(f.gm)
					]),
					_List_fromArray(
					[
						'Test',
						$author$project$Coefficients$f2(f.gn)
					]),
					_List_fromArray(
					[
						'Comment',
						$author$project$Coefficients$f2(f.gk)
					]),
					_List_fromArray(
					[
						'Doc',
						$author$project$Coefficients$f2(f.gl)
					]),
					_List_fromArray(
					[
						'Blank',
						$author$project$Coefficients$f2(w.cl.gj)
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
						'edit_fraction < ' + $author$project$Coefficients$percent(b.kh)
					]),
					_List_fromArray(
					[
						'Medium-Low',
						$author$project$Coefficients$f2(b.fu),
						'edit_fraction < ' + $author$project$Coefficients$percent(b.ki)
					]),
					_List_fromArray(
					[
						'Medium-High',
						$author$project$Coefficients$f2(b.ft),
						'edit_fraction < ' + $author$project$Coefficients$percent(b.eU)
					]),
					_List_fromArray(
					[
						'High',
						$author$project$Coefficients$f2(b.fr),
						'edit_fraction >= ' + $author$project$Coefficients$percent(b.eU)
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
					$author$project$Coefficients$f2(w.cl.jQ),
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
					$author$project$Coefficients$f2(w.dw.kt),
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
					!_Utils_eq(effectiveComplexity, w.dw),
					effectiveComplexity),
					A3(
					$author$project$Coefficients$contentTypeFactorsTable,
					!_Utils_eq(effectiveContentFactors, w.cl),
					w,
					effectiveContentFactors),
					$author$project$Coefficients$removedPointsTable(w),
					A2(
					$author$project$Coefficients$traceabilityPtsTable,
					!_Utils_eq(effectiveTraceabilityWeight, w.kx.kB),
					effectiveTraceabilityWeight),
					$author$project$Coefficients$sizeUnitTable(w)
				]));
	});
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
	return ((factors.gm !== 1.0) || (factors.gn !== 1.0)) ? _List_fromArray(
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
var $elm$html$Html$Attributes$disabled = $elm$html$Html$Attributes$boolProperty('disabled');
var $author$project$WeightsPanel$effectiveCopyMatchThreshold = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.ba);
	});
var $author$project$WeightsPanel$effectiveMoveMatchThreshold = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.bb);
	});
var $author$project$WeightsPanel$h3_ = A2(
	$elm$html$Html$h3,
	_List_Nil,
	_List_fromArray(
		[
			$elm$html$Html$text('Adjust Novelty Bucket Weights')
		]));
var $author$project$WeightsPanel$classificationDisabledTooltip = 'Changes which bucket a line lands in, or whether a block counts as moved/copied -- this needs a real rescan, which only the dashboard (not this static report) can do. Open this PR from the dashboard to use it.';
var $elm$html$Html$Attributes$title = $elm$html$Html$Attributes$stringProperty('title');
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
var $elm$html$Html$Attributes$for = $elm$html$Html$Attributes$stringProperty('htmlFor');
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
				_List_fromArray(
					[
						$elm$html$Html$Attributes$for('traceability-weight')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Traceability Weight')
					])),
				A2(
				$elm$html$Html$input,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$type_('range'),
						$elm$html$Html$Attributes$id('traceability-weight'),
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
						current.dt,
						F2(
							function (c, v) {
								return _Utils_update(
									c,
									{dt: v});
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
					currentContentFactors.gm,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gm: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Test',
					currentContentFactors.gn,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gn: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Comment',
					currentContentFactors.gk,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gk: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Doc',
					currentContentFactors.gl,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gl: v});
						}))
				]),
			$author$project$WeightsPanel$contentFactorWarning(currentContentFactors));
		var complexityRows = _List_fromArray(
			[
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Plain',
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
				'Branching',
				currentComplexity.fG,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fG: v});
					})),
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Nested',
				currentComplexity.fI,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fI: v});
					})),
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Cap',
				currentComplexity.fH,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fH: v});
					}))
			]);
		var classificationRows = _List_fromArray(
			[
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Low / Medium-Low cutoff',
				current.kh,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{kh: v});
					})),
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Medium-Low / Medium-High cutoff',
				current.ki,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{ki: v});
					})),
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Medium-High / High cutoff',
				current.eU,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{eU: v});
					})),
				A4($author$project$WeightsPanel$matchThresholdSliderRow, canRescan, 'Move match threshold', currentMoveMatchThreshold, $author$project$WeightsPanel$SetMoveMatchThreshold),
				A4($author$project$WeightsPanel$matchThresholdSliderRow, canRescan, 'Copy match threshold', currentCopyMatchThreshold, $author$project$WeightsPanel$SetCopyMatchThreshold)
			]);
		var adjusted = (!_Utils_eq(state.a9, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.bc, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.aP, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.aQ, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.bb, $elm$core$Maybe$Nothing)) || (!_Utils_eq(state.ba, $elm$core$Maybe$Nothing))))));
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
var $author$project$WeightedBreakdownTable$viewStateTable = F5(
	function (label, toMsg, config, tableState, rows) {
		if (!rows.b) {
			return $elm$html$Html$text('');
		} else {
			var nonEmpty = rows;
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
								$elm$html$Html$text(
								label + (' (' + ($elm$core$String$fromInt(
									$elm$core$List$length(nonEmpty)) + ')')))
							])),
						A4($author$project$Table$view, toMsg, config, tableState, nonEmpty)
					]));
		}
	});
var $author$project$WeightedBreakdownTable$view = F6(
	function (state, legendColumns, orientationLines, weights, chartsEnabled, rows) {
		var scoredRows = function () {
			if (!weights.$) {
				var w = weights.a;
				var effectiveContent = A2($author$project$WeightsPanel$effectiveContentFactors, w.cl, state.I);
				return A7(
					$author$project$WeightedBreakdownTable$applyLiveWeightsToRows,
					A2($author$project$WeightsPanel$effectiveBuckets, w.fx, state.I),
					$author$project$WeightsPanel$liveComplexity(state.I),
					$author$project$WeightsPanel$liveContentFactors(state.I),
					effectiveContent.gm,
					effectiveContent.gn,
					A2($author$project$WeightsPanel$effectiveTraceabilityWeight, w.kx.kB, state.I),
					rows);
			} else {
				return rows;
			}
		}();
		var merged = A2($author$project$WeightedBreakdownTable$rowsForState, 'merged', scoredRows);
		var closed = A2($author$project$WeightedBreakdownTable$rowsForState, 'closed', scoredRows);
		return ($elm$core$List$isEmpty(merged) && $elm$core$List$isEmpty(closed)) ? $elm$html$Html$text('') : A2(
			$elm$html$Html$details,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$summary,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$h2,
							_List_fromArray(
								[
									A2($elm$html$Html$Attributes$style, 'display', 'inline')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(
									'Weighted Change Breakdown (' + ($elm$core$String$fromInt(
										$elm$core$List$length(merged) + $elm$core$List$length(closed)) + ' PRs)'))
								]))
						])),
					A2(
					$elm$html$Html$a,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$id('weighted-breakdown')
						]),
					_List_Nil),
					A2($author$project$Notices$bulletSection, 'How to read this table', orientationLines),
					function () {
					if (!weights.$) {
						var w = weights.a;
						var showCopySlider = A2(
							$elm$core$List$any,
							function (r) {
								return A2(
									$elm$core$Maybe$withDefault,
									false,
									A2(
										$elm$core$Maybe$map,
										function (b) {
											return b.fL > 0;
										},
										$author$project$WeightedBreakdownTable$breakdownOf(r)));
							},
							_Utils_ap(merged, closed));
						return A2(
							$elm$html$Html$map,
							$author$project$WeightedBreakdownTable$PanelMsg,
							A9($author$project$WeightsPanel$view, w.fx, w.dw, w.cl, w.kx.kB, w.ek.el, w.dx.dA, showCopySlider, $author$project$WeightedBreakdownTable$staticReportCanRescan, state.I));
					} else {
						return $elm$html$Html$text('');
					}
				}(),
					A3($author$project$WeightedBreakdownTable$chartsMount, state, chartsEnabled, merged),
					A5(
					$author$project$WeightedBreakdownTable$viewStateTable,
					'Merged PRs',
					$author$project$WeightedBreakdownTable$MergedMsg,
					$author$project$WeightedBreakdownTable$configFor('weighted-breakdown-merged-table'),
					state.cE,
					merged),
					A5(
					$author$project$WeightedBreakdownTable$viewStateTable,
					'Closed PRs',
					$author$project$WeightedBreakdownTable$ClosedMsg,
					$author$project$WeightedBreakdownTable$configFor('weighted-breakdown-closed-table'),
					state.bY,
					closed),
					$author$project$Legend$view(legendColumns),
					function () {
					if (!weights.$) {
						var w = weights.a;
						return A5(
							$author$project$Coefficients$view,
							A2($author$project$WeightsPanel$effectiveBuckets, w.fx, state.I),
							A2($author$project$WeightsPanel$effectiveComplexity, w.dw, state.I),
							A2($author$project$WeightsPanel$effectiveContentFactors, w.cl, state.I),
							A2($author$project$WeightsPanel$effectiveTraceabilityWeight, w.kx.kB, state.I),
							w);
					} else {
						var err = weights.a;
						return $elm$html$Html$text(
							'Failed to load coefficients: ' + $elm$json$Json$Decode$errorToString(err));
					}
				}()
				]));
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
var $author$project$Main$viewApp = F2(
	function (model, rows) {
		var noticesFor = function (pick) {
			return A2(
				$elm$core$Result$withDefault,
				_List_Nil,
				A2($elm$core$Result$map, pick, model.bd));
		};
		var legendFor = function (pick) {
			return A2(
				$elm$core$Result$withDefault,
				_List_Nil,
				A2($elm$core$Result$map, pick, model.a8));
		};
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$map,
					$author$project$Main$ThemeToggleMsg,
					$author$project$ThemeToggle$view(model.bJ)),
					$author$project$KpiStrip$view(rows),
					$author$project$Toc$view(rows),
					A2(
					$elm$html$Html$map,
					$author$project$Main$DeliveredSummaryTableMsg,
					A4(
						$author$project$DeliveredSummaryTable$view,
						model.bt,
						legendFor(
							function ($) {
								return $.f9;
							}),
						model.aA,
						rows)),
					A2(
					$elm$html$Html$map,
					$author$project$Main$ModuleSummaryTableMsg,
					A3(
						$author$project$ModuleSummaryTable$view,
						model.by,
						legendFor(
							function ($) {
								return $.iv;
							}),
						rows)),
					A2(
					$elm$html$Html$map,
					$author$project$Main$LocVelocityTableMsg,
					A4(
						$author$project$LocVelocityTable$view,
						model.bx,
						legendFor(
							function ($) {
								return $.ho;
							}),
						model.aA,
						rows)),
					A2(
					$elm$html$Html$map,
					$author$project$Main$ChurnMsg,
					A3(
						$author$project$Churn$view,
						model.dv,
						legendFor(
							function ($) {
								return $.dv;
							}),
						rows)),
					A2(
					$elm$html$Html$map,
					$author$project$Main$WeightedBreakdownTableMsg,
					A6(
						$author$project$WeightedBreakdownTable$view,
						model.bR,
						legendFor(
							function ($) {
								return $.kK;
							}),
						noticesFor(
							function ($) {
								return $.kL;
							}),
						model.bl,
						model.aA,
						rows)),
					A2(
					$elm$html$Html$map,
					$author$project$Main$ReportTableMsg,
					A4(
						$author$project$ReportTable$view,
						model.bF,
						legendFor(
							function ($) {
								return $.jU;
							}),
						noticesFor(
							function ($) {
								return $.e2;
							}),
						rows)),
					A2(
					$elm$html$Html$map,
					$author$project$Main$OpenPrsTableMsg,
					A2($author$project$OpenPrsTable$view, model.bA, rows))
				]));
	});
var $author$project$Main$view = function (model) {
	var _v0 = model.ca;
	if (!_v0.$) {
		var rows = _v0.a;
		return A2($author$project$Main$viewApp, model, rows);
	} else {
		return $author$project$Model$view(model.ca);
	}
};
var $author$project$Main$main = $elm$browser$Browser$element(
	{
		hf: $author$project$Main$init,
		kc: function (_v0) {
			return $elm$core$Platform$Sub$none;
		},
		kE: $author$project$Main$update,
		kI: $author$project$Main$view
	});
_Platform_export({'Main':{'init':$author$project$Main$main(
	A2(
		$elm$json$Json$Decode$andThen,
		function (weights) {
			return A2(
				$elm$json$Json$Decode$andThen,
				function (theme) {
					return A2(
						$elm$json$Json$Decode$andThen,
						function (rows) {
							return A2(
								$elm$json$Json$Decode$andThen,
								function (notices) {
									return A2(
										$elm$json$Json$Decode$andThen,
										function (legends) {
											return A2(
												$elm$json$Json$Decode$andThen,
												function (charts) {
													return $elm$json$Json$Decode$succeed(
														{aA: charts, a8: legends, bd: notices, cW: rows, dg: theme, bl: weights});
												},
												A2($elm$json$Json$Decode$field, 'charts', $elm$json$Json$Decode$bool));
										},
										A2($elm$json$Json$Decode$field, 'legends', $elm$json$Json$Decode$string));
								},
								A2($elm$json$Json$Decode$field, 'notices', $elm$json$Json$Decode$string));
						},
						A2($elm$json$Json$Decode$field, 'rows', $elm$json$Json$Decode$string));
				},
				A2($elm$json$Json$Decode$field, 'theme', $elm$json$Json$Decode$string));
		},
		A2($elm$json$Json$Decode$field, 'weights', $elm$json$Json$Decode$string)))(0)}});}(this));