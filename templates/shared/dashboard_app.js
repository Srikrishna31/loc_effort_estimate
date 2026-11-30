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
	if (region.cV.br === region.dS.br)
	{
		return 'on line ' + region.cV.br;
	}
	return 'on lines ' + region.cV.br + ' through ' + region.dS.br;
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
		impl.hA,
		impl.kJ,
		impl.ki,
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
		iL: func(record.iL),
		kh: record.kh,
		jW: record.jW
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
		var message = !tag ? value : tag < 3 ? value.a : value.iL;
		var stopPropagation = tag == 1 ? value.b : tag == 3 && value.kh;
		var currentEventNode = (
			stopPropagation && event.stopPropagation(),
			(tag == 2 ? value.b : tag == 3 && value.jW) && event.preventDefault(),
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
		impl.hA,
		impl.kJ,
		impl.ki,
		function(sendToApp, initialModel) {
			var view = impl.kM;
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
		impl.hA,
		impl.kJ,
		impl.ki,
		function(sendToApp, initialModel) {
			var divertHrefToApp = impl.cO && impl.cO(sendToApp)
			var view = impl.kM;
			var title = _VirtualDom_doc.title;
			var bodyNode = _VirtualDom_doc.body;
			var currNode = _VirtualDom_virtualize(bodyNode);
			return _Browser_makeAnimator(initialModel, function(model)
			{
				_VirtualDom_divertHrefToApp = divertHrefToApp;
				var doc = view(model);
				var nextNode = _VirtualDom_node('body')(_List_Nil)(doc.dg);
				var patches = _VirtualDom_diff(currNode, nextNode);
				bodyNode = _VirtualDom_applyPatches(bodyNode, currNode, patches, sendToApp);
				currNode = nextNode;
				_VirtualDom_divertHrefToApp = 0;
				(title !== doc.fo) && (_VirtualDom_doc.title = title = doc.fo);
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
	var onUrlChange = impl.jH;
	var onUrlRequest = impl.jI;
	var key = function() { key.a(onUrlChange(_Browser_getUrl())); };

	return _Browser_document({
		cO: function(sendToApp)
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
							&& curr.eO === next.eO
							&& curr.d7 === next.d7
							&& curr.eG.a === next.eG.a
						)
							? $elm$browser$Browser$Internal(next)
							: $elm$browser$Browser$External(href)
					));
				}
			});
		},
		hA: function(flags)
		{
			return A3(impl.hA, flags, _Browser_getUrl(), key);
		},
		kM: impl.kM,
		kJ: impl.kJ,
		ki: impl.ki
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
		? { g6: 'hidden', fW: 'visibilitychange' }
		:
	(typeof _VirtualDom_doc.mozHidden !== 'undefined')
		? { g6: 'mozHidden', fW: 'mozvisibilitychange' }
		:
	(typeof _VirtualDom_doc.msHidden !== 'undefined')
		? { g6: 'msHidden', fW: 'msvisibilitychange' }
		:
	(typeof _VirtualDom_doc.webkitHidden !== 'undefined')
		? { g6: 'webkitHidden', fW: 'webkitvisibilitychange' }
		: { g6: 'hidden', fW: 'visibilitychange' };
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
		e_: _Browser_getScene(),
		bF: {
			fC: _Browser_window.pageXOffset,
			ca: _Browser_window.pageYOffset,
			kO: _Browser_doc.documentElement.clientWidth,
			d5: _Browser_doc.documentElement.clientHeight
		}
	};
}

function _Browser_getScene()
{
	var body = _Browser_doc.body;
	var elem = _Browser_doc.documentElement;
	return {
		kO: Math.max(body.scrollWidth, body.offsetWidth, elem.scrollWidth, elem.offsetWidth, elem.clientWidth),
		d5: Math.max(body.scrollHeight, body.offsetHeight, elem.scrollHeight, elem.offsetHeight, elem.clientHeight)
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
			e_: {
				kO: node.scrollWidth,
				d5: node.scrollHeight
			},
			bF: {
				fC: node.scrollLeft,
				ca: node.scrollTop,
				kO: node.clientWidth,
				d5: node.clientHeight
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
			e_: _Browser_getScene(),
			bF: {
				fC: x,
				ca: y,
				kO: _Browser_doc.documentElement.clientWidth,
				d5: _Browser_doc.documentElement.clientHeight
			},
			bO: {
				fC: x + rect.left,
				ca: y + rect.top,
				kO: rect.width,
				d5: rect.height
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



// SEND REQUEST

var _Http_toTask = F3(function(router, toTask, request)
{
	return _Scheduler_binding(function(callback)
	{
		function done(response) {
			callback(toTask(request.dU.a(response)));
		}

		var xhr = new XMLHttpRequest();
		xhr.addEventListener('error', function() { done($elm$http$Http$NetworkError_); });
		xhr.addEventListener('timeout', function() { done($elm$http$Http$Timeout_); });
		xhr.addEventListener('load', function() { done(_Http_toResponse(request.dU.b, xhr)); });
		$elm$core$Maybe$isJust(request.fu) && _Http_track(router, xhr, request.fu.a);

		try {
			xhr.open(request.ej, request.fw, true);
		} catch (e) {
			return done($elm$http$Http$BadUrl_(request.fw));
		}

		_Http_configureRequest(xhr, request);

		request.dg.a && xhr.setRequestHeader('Content-Type', request.dg.a);
		xhr.send(request.dg.b);

		return function() { xhr.c = true; xhr.abort(); };
	});
});


// CONFIGURE

function _Http_configureRequest(xhr, request)
{
	for (var headers = request.d4; headers.b; headers = headers.b) // WHILE_CONS
	{
		xhr.setRequestHeader(headers.a.a, headers.a.b);
	}
	xhr.timeout = request.fn.a || 0;
	xhr.responseType = request.dU.d;
	xhr.withCredentials = request.fJ;
}


// RESPONSES

function _Http_toResponse(toBody, xhr)
{
	return A2(
		200 <= xhr.status && xhr.status < 300 ? $elm$http$Http$GoodStatus_ : $elm$http$Http$BadStatus_,
		_Http_toMetadata(xhr),
		toBody(xhr.response)
	);
}


// METADATA

function _Http_toMetadata(xhr)
{
	return {
		fw: xhr.responseURL,
		fa: xhr.status,
		fc: xhr.statusText,
		d4: _Http_parseHeaders(xhr.getAllResponseHeaders())
	};
}


// HEADERS

function _Http_parseHeaders(rawHeaders)
{
	if (!rawHeaders)
	{
		return $elm$core$Dict$empty;
	}

	var headers = $elm$core$Dict$empty;
	var headerPairs = rawHeaders.split('\r\n');
	for (var i = headerPairs.length; i--; )
	{
		var headerPair = headerPairs[i];
		var index = headerPair.indexOf(': ');
		if (index > 0)
		{
			var key = headerPair.substring(0, index);
			var value = headerPair.substring(index + 2);

			headers = A3($elm$core$Dict$update, key, function(oldValue) {
				return $elm$core$Maybe$Just($elm$core$Maybe$isJust(oldValue)
					? value + ', ' + oldValue.a
					: value
				);
			}, headers);
		}
	}
	return headers;
}


// EXPECT

var _Http_expect = F3(function(type, toBody, toValue)
{
	return {
		$: 0,
		d: type,
		b: toBody,
		a: toValue
	};
});

var _Http_mapExpect = F2(function(func, expect)
{
	return {
		$: 0,
		d: expect.d,
		b: expect.b,
		a: function(x) { return func(expect.a(x)); }
	};
});

function _Http_toDataView(arrayBuffer)
{
	return new DataView(arrayBuffer);
}


// BODY and PARTS

var _Http_emptyBody = { $: 0 };
var _Http_pair = F2(function(a, b) { return { $: 0, a: a, b: b }; });

function _Http_toFormData(parts)
{
	for (var formData = new FormData(); parts.b; parts = parts.b) // WHILE_CONS
	{
		var part = parts.a;
		formData.append(part.a, part.b);
	}
	return formData;
}

var _Http_bytesToBlob = F2(function(mime, bytes)
{
	return new Blob([bytes], { type: mime });
});


// PROGRESS

function _Http_track(router, xhr, tracker)
{
	// TODO check out lengthComputable on loadstart event

	xhr.upload.addEventListener('progress', function(event) {
		if (xhr.c) { return; }
		_Scheduler_rawSpawn(A2($elm$core$Platform$sendToSelf, router, _Utils_Tuple2(tracker, $elm$http$Http$Sending({
			kb: event.loaded,
			e4: event.total
		}))));
	});
	xhr.addEventListener('progress', function(event) {
		if (xhr.c) { return; }
		_Scheduler_rawSpawn(A2($elm$core$Platform$sendToSelf, router, _Utils_Tuple2(tracker, $elm$http$Http$Receiving({
			j$: event.loaded,
			e4: event.lengthComputable ? $elm$core$Maybe$Just(event.total) : $elm$core$Maybe$Nothing
		}))));
	});
}


function _Time_now(millisToPosix)
{
	return _Scheduler_binding(function(callback)
	{
		callback(_Scheduler_succeed(millisToPosix(Date.now())));
	});
}

var _Time_setInterval = F2(function(interval, task)
{
	return _Scheduler_binding(function(callback)
	{
		var id = setInterval(function() { _Scheduler_rawSpawn(task); }, interval);
		return function() { clearInterval(id); };
	});
});

function _Time_here()
{
	return _Scheduler_binding(function(callback)
	{
		callback(_Scheduler_succeed(
			A2($elm$time$Time$customZone, -(new Date().getTimezoneOffset()), _List_Nil)
		));
	});
}


function _Time_getZoneName()
{
	return _Scheduler_binding(function(callback)
	{
		try
		{
			var name = $elm$time$Time$Name(Intl.DateTimeFormat().resolvedOptions().timeZone);
		}
		catch (e)
		{
			var name = $elm$time$Time$Offset(new Date().getTimezoneOffset());
		}
		callback(_Scheduler_succeed(name));
	});
}


function _Url_percentEncode(string)
{
	return encodeURIComponent(string);
}

function _Url_percentDecode(string)
{
	try
	{
		return $elm$core$Maybe$Just(decodeURIComponent(string));
	}
	catch (e)
	{
		return $elm$core$Maybe$Nothing;
	}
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
var $elm$core$Maybe$Just = function (a) {
	return {$: 0, a: a};
};
var $elm$core$Maybe$Nothing = {$: 1};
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
		if (!builder.u) {
			return A4(
				$elm$core$Array$Array_elm_builtin,
				$elm$core$Elm$JsArray$length(builder.B),
				$elm$core$Array$shiftStep,
				$elm$core$Elm$JsArray$empty,
				builder.B);
		} else {
			var treeLen = builder.u * $elm$core$Array$branchFactor;
			var depth = $elm$core$Basics$floor(
				A2($elm$core$Basics$logBase, $elm$core$Array$branchFactor, treeLen - 1));
			var correctNodeList = reverseNodeList ? $elm$core$List$reverse(builder.C) : builder.C;
			var tree = A2($elm$core$Array$treeFromBuilder, correctNodeList, builder.u);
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
					{C: nodeList, u: (len / $elm$core$Array$branchFactor) | 0, B: tail});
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
		return {d$: fragment, d7: host, jN: path, eG: port_, eO: protocol, eP: query};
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
var $author$project$DashboardMain$Loading = {$: 0};
var $author$project$DashboardMain$RescanIdle = {$: 0};
var $author$project$DashboardMain$SaveIdle = {$: 0};
var $author$project$DashboardMain$ScanMsg = function (a) {
	return {$: 6, a: a};
};
var $author$project$DashboardMain$Trends = 2;
var $elm$core$Platform$Cmd$batch = _Platform_batch;
var $author$project$DashboardMain$GotWeights = function (a) {
	return {$: 11, a: a};
};
var $author$project$Generated$Types$EffortWeights = F7(
	function (buckets, moveDetect, crossPrMove, copyDetect, complexity, content, traceability) {
		return {bK: buckets, cd: complexity, bL: content, ce: copyDetect, dF: crossPrMove, cC: moveDetect, b4: traceability};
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
											return {di: bucketCopy, dj: bucketFormatting, dk: bucketHigh, dl: bucketLow, dm: bucketMediumHigh, dn: bucketMediumLow, $7: bucketMove, dp: bucketNew, fk: thresholdLow, fl: thresholdMediumHigh, fm: thresholdMediumLow};
										};
									};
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
		return {dt: complexityBranch, du: complexityCap, dv: complexityNested, dw: complexityPlain, fq: tokensPerUnit};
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
		return {dW: factorBlank, dX: factorComment, dY: factorDoc, gG: factorProduction, gH: factorTest, eS: removedContentWeight};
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
		return {dx: copyDetectLshBands, dy: copyDetectLshRows, cf: copyDetectMatchThreshold, dz: copyDetectMaxTreeFiles, dA: copyDetectMinTokens, dB: copyDetectMinhashCount, dC: copyDetectShingleSize};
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
		return {dG: crossPrMoveCandidateBudget, dH: crossPrMoveMatchThreshold, dI: crossPrMoveMaxDays, dJ: crossPrMoveMinDistinctTokens, dK: crossPrMoveMinTokens};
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
		return {er: moveCandidateBudget, cD: moveMatchThreshold, es: moveMinDistinctTokens, et: moveMinTokens};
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
		return {ft: traceabilityTagPatterns, b5: traceabilityWeight};
	});
var $elm$json$Json$Decode$list = _Json_decodeList;
var $elm$json$Json$Decode$string = _Json_decodeString;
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
var $elm$json$Json$Decode$decodeString = _Json_runOnString;
var $elm$http$Http$BadStatus_ = F2(
	function (a, b) {
		return {$: 3, a: a, b: b};
	});
var $elm$http$Http$BadUrl_ = function (a) {
	return {$: 0, a: a};
};
var $elm$http$Http$GoodStatus_ = F2(
	function (a, b) {
		return {$: 4, a: a, b: b};
	});
var $elm$http$Http$NetworkError_ = {$: 2};
var $elm$http$Http$Receiving = function (a) {
	return {$: 1, a: a};
};
var $elm$http$Http$Sending = function (a) {
	return {$: 0, a: a};
};
var $elm$http$Http$Timeout_ = {$: 1};
var $elm$core$Dict$RBEmpty_elm_builtin = {$: -2};
var $elm$core$Dict$empty = $elm$core$Dict$RBEmpty_elm_builtin;
var $elm$core$Maybe$isJust = function (maybe) {
	if (!maybe.$) {
		return true;
	} else {
		return false;
	}
};
var $elm$core$Platform$sendToSelf = _Platform_sendToSelf;
var $elm$core$Basics$compare = _Utils_compare;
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
var $elm$core$Basics$composeR = F3(
	function (f, g, x) {
		return g(
			f(x));
	});
var $elm$http$Http$expectStringResponse = F2(
	function (toMsg, toResult) {
		return A3(
			_Http_expect,
			'',
			$elm$core$Basics$identity,
			A2($elm$core$Basics$composeR, toResult, toMsg));
	});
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
var $elm$http$Http$BadBody = function (a) {
	return {$: 4, a: a};
};
var $elm$http$Http$BadStatus = function (a) {
	return {$: 3, a: a};
};
var $elm$http$Http$BadUrl = function (a) {
	return {$: 0, a: a};
};
var $elm$http$Http$NetworkError = {$: 2};
var $elm$http$Http$Timeout = {$: 1};
var $elm$http$Http$resolve = F2(
	function (toResult, response) {
		switch (response.$) {
			case 0:
				var url = response.a;
				return $elm$core$Result$Err(
					$elm$http$Http$BadUrl(url));
			case 1:
				return $elm$core$Result$Err($elm$http$Http$Timeout);
			case 2:
				return $elm$core$Result$Err($elm$http$Http$NetworkError);
			case 3:
				var metadata = response.a;
				return $elm$core$Result$Err(
					$elm$http$Http$BadStatus(metadata.fa));
			default:
				var body = response.b;
				return A2(
					$elm$core$Result$mapError,
					$elm$http$Http$BadBody,
					toResult(body));
		}
	});
var $elm$http$Http$expectJson = F2(
	function (toMsg, decoder) {
		return A2(
			$elm$http$Http$expectStringResponse,
			toMsg,
			$elm$http$Http$resolve(
				function (string) {
					return A2(
						$elm$core$Result$mapError,
						$elm$json$Json$Decode$errorToString,
						A2($elm$json$Json$Decode$decodeString, decoder, string));
				}));
	});
var $elm$http$Http$emptyBody = _Http_emptyBody;
var $elm$http$Http$Request = function (a) {
	return {$: 1, a: a};
};
var $elm$http$Http$State = F2(
	function (reqs, subs) {
		return {eU: reqs, ff: subs};
	});
var $elm$http$Http$init = $elm$core$Task$succeed(
	A2($elm$http$Http$State, $elm$core$Dict$empty, _List_Nil));
var $elm$core$Process$kill = _Scheduler_kill;
var $elm$core$Process$spawn = _Scheduler_spawn;
var $elm$http$Http$updateReqs = F3(
	function (router, cmds, reqs) {
		updateReqs:
		while (true) {
			if (!cmds.b) {
				return $elm$core$Task$succeed(reqs);
			} else {
				var cmd = cmds.a;
				var otherCmds = cmds.b;
				if (!cmd.$) {
					var tracker = cmd.a;
					var _v2 = A2($elm$core$Dict$get, tracker, reqs);
					if (_v2.$ === 1) {
						var $temp$router = router,
							$temp$cmds = otherCmds,
							$temp$reqs = reqs;
						router = $temp$router;
						cmds = $temp$cmds;
						reqs = $temp$reqs;
						continue updateReqs;
					} else {
						var pid = _v2.a;
						return A2(
							$elm$core$Task$andThen,
							function (_v3) {
								return A3(
									$elm$http$Http$updateReqs,
									router,
									otherCmds,
									A2($elm$core$Dict$remove, tracker, reqs));
							},
							$elm$core$Process$kill(pid));
					}
				} else {
					var req = cmd.a;
					return A2(
						$elm$core$Task$andThen,
						function (pid) {
							var _v4 = req.fu;
							if (_v4.$ === 1) {
								return A3($elm$http$Http$updateReqs, router, otherCmds, reqs);
							} else {
								var tracker = _v4.a;
								return A3(
									$elm$http$Http$updateReqs,
									router,
									otherCmds,
									A3($elm$core$Dict$insert, tracker, pid, reqs));
							}
						},
						$elm$core$Process$spawn(
							A3(
								_Http_toTask,
								router,
								$elm$core$Platform$sendToApp(router),
								req)));
				}
			}
		}
	});
var $elm$http$Http$onEffects = F4(
	function (router, cmds, subs, state) {
		return A2(
			$elm$core$Task$andThen,
			function (reqs) {
				return $elm$core$Task$succeed(
					A2($elm$http$Http$State, reqs, subs));
			},
			A3($elm$http$Http$updateReqs, router, cmds, state.eU));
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
var $elm$http$Http$maybeSend = F4(
	function (router, desiredTracker, progress, _v0) {
		var actualTracker = _v0.a;
		var toMsg = _v0.b;
		return _Utils_eq(desiredTracker, actualTracker) ? $elm$core$Maybe$Just(
			A2(
				$elm$core$Platform$sendToApp,
				router,
				toMsg(progress))) : $elm$core$Maybe$Nothing;
	});
var $elm$http$Http$onSelfMsg = F3(
	function (router, _v0, state) {
		var tracker = _v0.a;
		var progress = _v0.b;
		return A2(
			$elm$core$Task$andThen,
			function (_v1) {
				return $elm$core$Task$succeed(state);
			},
			$elm$core$Task$sequence(
				A2(
					$elm$core$List$filterMap,
					A3($elm$http$Http$maybeSend, router, tracker, progress),
					state.ff)));
	});
var $elm$http$Http$Cancel = function (a) {
	return {$: 0, a: a};
};
var $elm$http$Http$cmdMap = F2(
	function (func, cmd) {
		if (!cmd.$) {
			var tracker = cmd.a;
			return $elm$http$Http$Cancel(tracker);
		} else {
			var r = cmd.a;
			return $elm$http$Http$Request(
				{
					fJ: r.fJ,
					dg: r.dg,
					dU: A2(_Http_mapExpect, func, r.dU),
					d4: r.d4,
					ej: r.ej,
					fn: r.fn,
					fu: r.fu,
					fw: r.fw
				});
		}
	});
var $elm$http$Http$MySub = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$http$Http$subMap = F2(
	function (func, _v0) {
		var tracker = _v0.a;
		var toMsg = _v0.b;
		return A2(
			$elm$http$Http$MySub,
			tracker,
			A2($elm$core$Basics$composeR, toMsg, func));
	});
_Platform_effectManagers['Http'] = _Platform_createManager($elm$http$Http$init, $elm$http$Http$onEffects, $elm$http$Http$onSelfMsg, $elm$http$Http$cmdMap, $elm$http$Http$subMap);
var $elm$http$Http$command = _Platform_leaf('Http');
var $elm$http$Http$subscription = _Platform_leaf('Http');
var $elm$http$Http$request = function (r) {
	return $elm$http$Http$command(
		$elm$http$Http$Request(
			{fJ: false, dg: r.dg, dU: r.dU, d4: r.d4, ej: r.ej, fn: r.fn, fu: r.fu, fw: r.fw}));
};
var $elm$http$Http$get = function (r) {
	return $elm$http$Http$request(
		{dg: $elm$http$Http$emptyBody, dU: r.dU, d4: _List_Nil, ej: 'GET', fn: $elm$core$Maybe$Nothing, fu: $elm$core$Maybe$Nothing, fw: r.fw});
};
var $author$project$DashboardMain$fetchWeights = $elm$http$Http$get(
	{
		dU: A2($elm$http$Http$expectJson, $author$project$DashboardMain$GotWeights, $author$project$Generated$Types$effortWeightsDecoder),
		fw: '/api/weights'
	});
var $author$project$Dashboard$Scan$Checking = {$: 0};
var $author$project$Dashboard$Scan$StatusReceived = F2(
	function (a, b) {
		return {$: 3, a: a, b: b};
	});
var $author$project$Dashboard$Scan$Progress = F3(
	function (phase, completed, total) {
		return {cc: completed, E: phase, b3: total};
	});
var $author$project$Dashboard$Scan$Status = F6(
	function (running, progress, finishedAt, lastResult, lastPrCount, lastError) {
		return {as: finishedAt, ef: lastError, eg: lastPrCount, cu: lastResult, eN: progress, bY: running};
	});
var $elm$json$Json$Decode$map3 = _Json_map3;
var $elm$json$Json$Decode$map6 = _Json_map6;
var $elm$json$Json$Decode$oneOf = _Json_oneOf;
var $elm$json$Json$Decode$maybe = function (decoder) {
	return $elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, decoder),
				$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
			]));
};
var $elm$json$Json$Decode$null = _Json_decodeNull;
var $elm$json$Json$Decode$nullable = function (decoder) {
	return $elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				$elm$json$Json$Decode$null($elm$core$Maybe$Nothing),
				A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, decoder)
			]));
};
var $author$project$Dashboard$Scan$statusDecoder = A7(
	$elm$json$Json$Decode$map6,
	$author$project$Dashboard$Scan$Status,
	A2($elm$json$Json$Decode$field, 'running', $elm$json$Json$Decode$bool),
	$elm$json$Json$Decode$maybe(
		A2(
			$elm$json$Json$Decode$field,
			'progress',
			A4(
				$elm$json$Json$Decode$map3,
				$author$project$Dashboard$Scan$Progress,
				A2($elm$json$Json$Decode$field, 'phase', $elm$json$Json$Decode$string),
				A2($elm$json$Json$Decode$field, 'completed_repository_passes', $elm$json$Json$Decode$int),
				A2($elm$json$Json$Decode$field, 'total_repository_passes', $elm$json$Json$Decode$int)))),
	A2(
		$elm$json$Json$Decode$field,
		'finished_at',
		$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
	A2(
		$elm$json$Json$Decode$field,
		'last_result',
		$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
	A2(
		$elm$json$Json$Decode$field,
		'last_pr_count',
		$elm$json$Json$Decode$nullable($elm$json$Json$Decode$int)),
	A2(
		$elm$json$Json$Decode$field,
		'last_error',
		$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)));
var $author$project$Dashboard$Scan$requestStatus = function (generation) {
	return $elm$http$Http$request(
		{
			dg: $elm$http$Http$emptyBody,
			dU: A2(
				$elm$http$Http$expectJson,
				$author$project$Dashboard$Scan$StatusReceived(generation),
				$author$project$Dashboard$Scan$statusDecoder),
			d4: _List_Nil,
			ej: 'GET',
			fn: $elm$core$Maybe$Just(8000),
			fu: $elm$core$Maybe$Nothing,
			fw: '/api/scan/status'
		});
};
var $author$project$Dashboard$Scan$init = _Utils_Tuple2(
	{a4: false, as: $elm$core$Maybe$Nothing, ay: 0, E: $author$project$Dashboard$Scan$Checking, aX: $elm$core$Maybe$Nothing},
	$author$project$Dashboard$Scan$requestStatus(0));
var $author$project$Table$init = {aH: true, ax: $elm$core$Dict$empty, aa: $elm$core$Maybe$Nothing, aW: $elm$core$Maybe$Nothing};
var $author$project$WeightsPanel$init = {a7: $elm$core$Maybe$Nothing, aO: $elm$core$Maybe$Nothing, aP: $elm$core$Maybe$Nothing, a8: $elm$core$Maybe$Nothing, a9: $elm$core$Maybe$Nothing, ba: $elm$core$Maybe$Nothing};
var $author$project$Modern$Theme$Dark = 1;
var $author$project$Modern$Theme$Light = 0;
var $elm$core$Maybe$andThen = F2(
	function (callback, maybeValue) {
		if (!maybeValue.$) {
			var value = maybeValue.a;
			return callback(value);
		} else {
			return $elm$core$Maybe$Nothing;
		}
	});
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
var $author$project$DashboardMain$GotLocTrend = function (a) {
	return {$: 10, a: a};
};
var $author$project$DashboardMain$LocTrendRow = F4(
	function (bucket, userName, linesAdded, linesRemoved) {
		return {I: bucket, cw: linesAdded, cx: linesRemoved, b9: userName};
	});
var $elm$json$Json$Decode$map4 = _Json_map4;
var $author$project$DashboardMain$locTrendRowDecoder = A5(
	$elm$json$Json$Decode$map4,
	$author$project$DashboardMain$LocTrendRow,
	A2($elm$json$Json$Decode$field, 'bucket', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'user_name', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'lines_added', $elm$json$Json$Decode$int),
	A2($elm$json$Json$Decode$field, 'lines_removed', $elm$json$Json$Decode$int));
var $author$project$DashboardMain$fetchLocTrend = function (bucket) {
	return $elm$http$Http$get(
		{
			dU: A2(
				$elm$http$Http$expectJson,
				$author$project$DashboardMain$GotLocTrend,
				$elm$json$Json$Decode$list($author$project$DashboardMain$locTrendRowDecoder)),
			fw: '/api/trends/loc?bucket=' + bucket
		});
};
var $author$project$DashboardMain$GotMonthlyTrend = function (a) {
	return {$: 9, a: a};
};
var $author$project$Generated$Types$MonthlyTrendInfo = F3(
	function (month, openedPrs, mergedPrs) {
		return {iK: mergedPrs, iP: month, jJ: openedPrs};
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
var $author$project$DashboardMain$fetchMonthlyTrend = $elm$http$Http$get(
	{
		dU: A2(
			$elm$http$Http$expectJson,
			$author$project$DashboardMain$GotMonthlyTrend,
			$elm$json$Json$Decode$list($author$project$Generated$Types$monthlyTrendInfoDecoder)),
		fw: '/api/trends/monthly'
	});
var $author$project$DashboardMain$GotRows = function (a) {
	return {$: 0, a: a};
};
var $author$project$Generated$Types$DashboardPrRow = F5(
	function (workspace, identity, lifecycle, scan, overlay) {
		return {t: identity, cv: lifecycle, bc: overlay, af: scan, a1: workspace};
	});
var $author$project$Generated$Types$DashboardPrIdentity = F5(
	function (repo, prId, userName, title, prUrl) {
		return {aB: prId, jT: prUrl, aC: repo, fo: title, b9: userName};
	});
var $author$project$Generated$Types$dashboardPrIdentityDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'pr_url', $elm$json$Json$Decode$string));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'title', $elm$json$Json$Decode$string));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'user_name', $elm$json$Json$Decode$string));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'pr_id', $elm$json$Json$Decode$int));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'repo', $elm$json$Json$Decode$string));
					},
					$elm$json$Json$Decode$succeed($author$project$Generated$Types$DashboardPrIdentity))))));
var $author$project$Generated$Types$DashboardPrLifecycle = F3(
	function (createdOn, prState, updatedOn) {
		return {dE: createdOn, eH: prState, kK: updatedOn};
	});
var $author$project$Generated$Types$dashboardPrLifecycleDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'updated_on', $elm$json$Json$Decode$string));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'pr_state', $elm$json$Json$Decode$string));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'created_on', $elm$json$Json$Decode$string));
			},
			$elm$json$Json$Decode$succeed($author$project$Generated$Types$DashboardPrLifecycle))));
var $author$project$Generated$Types$DashboardPrOverlay = F5(
	function (statusText, statusColor, remarks, overrideUpdatedBy, overrideUpdatedAt) {
		return {jL: overrideUpdatedAt, jM: overrideUpdatedBy, eQ: remarks, fb: statusColor, fc: statusText};
	});
var $author$project$Generated$Types$dashboardPrOverlayDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2(
				$elm$json$Json$Decode$field,
				'override_updated_at',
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
					'override_updated_by',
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
						'remarks',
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
							'status_color',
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
								'status_text',
								$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)));
					},
					$elm$json$Json$Decode$succeed($author$project$Generated$Types$DashboardPrOverlay))))));
var $author$project$Generated$Types$DashboardPrScanStats = F4(
	function (linesAdded, linesRemoved, scannedAt, weightedLoc) {
		return {cw: linesAdded, cx: linesRemoved, ka: scannedAt, c3: weightedLoc};
	});
var $author$project$Generated$Types$WeightedLocInfo = F4(
	function (status, pointsAdded, pointsRemoved, breakdown) {
		return {cb: breakdown, jP: pointsAdded, jQ: pointsRemoved, e9: status};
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
																																																																																																																																																																													return {fI: addedPoints, f1: commentPoints, f5: copiedLines, f6: copyBranchComment, f7: copyBranchDoc, f8: copyBranchProduction, f9: copyBranchTest, ga: copyComment, gb: copyDoc, gc: copyNestedComment, gd: copyNestedDoc, ge: copyNestedProduction, gf: copyNestedTest, gg: copyNeutralCode, gh: copyNeutralComment, gi: copyNeutralDoc, gj: copyPlainComment, gk: copyPlainDoc, gl: copyPlainProduction, gm: copyPlainTest, gn: copyPoints, go: copyProduction, gp: copyTest, gz: docPoints, gL: formattingBranchComment, gM: formattingBranchDoc, gN: formattingBranchProduction, gO: formattingBranchTest, gP: formattingComment, gQ: formattingDoc, gR: formattingNestedComment, gS: formattingNestedDoc, gT: formattingNestedProduction, gU: formattingNestedTest, gV: formattingNeutralCode, gW: formattingNeutralComment, gX: formattingNeutralDoc, gY: formattingPlainComment, gZ: formattingPlainDoc, g_: formattingPlainProduction, g$: formattingPlainTest, g0: formattingPoints, g1: formattingProduction, g2: formattingTest, g7: highBranchComment, g8: highBranchDoc, g9: highBranchProduction, ha: highBranchTest, hb: highComment, hc: highDoc, hd: highNestedComment, he: highNestedDoc, hf: highNestedProduction, hg: highNestedTest, hh: highNeutralCode, hi: highNeutralComment, hj: highNeutralDoc, hk: highPlainComment, hl: highPlainDoc, hm: highPlainProduction, hn: highPlainTest, ho: highPoints, hp: highProduction, hq: highTest, hL: lowBranchComment, hM: lowBranchDoc, hN: lowBranchProduction, hO: lowBranchTest, hP: lowComment, hQ: lowDoc, hR: lowNestedComment, hS: lowNestedDoc, hT: lowNestedProduction, hU: lowNestedTest, hV: lowNeutralCode, hW: lowNeutralComment, hX: lowNeutralDoc, hY: lowPlainComment, hZ: lowPlainDoc, h_: lowPlainProduction, h$: lowPlainTest, h0: lowPoints, h1: lowProduction, h2: lowTest, h5: mediumHighBranchComment, h6: mediumHighBranchDoc, h7: mediumHighBranchProduction, h8: mediumHighBranchTest, h9: mediumHighComment, ia: mediumHighDoc, ib: mediumHighNestedComment, ic: mediumHighNestedDoc, id: mediumHighNestedProduction, ie: mediumHighNestedTest, $8: mediumHighNeutralCode, ig: mediumHighNeutralComment, ih: mediumHighNeutralDoc, ii: mediumHighPlainComment, ij: mediumHighPlainDoc, ik: mediumHighPlainProduction, il: mediumHighPlainTest, im: mediumHighPoints, $9: mediumHighProduction, io: mediumHighTest, ip: mediumLowBranchComment, iq: mediumLowBranchDoc, ir: mediumLowBranchProduction, is: mediumLowBranchTest, it: mediumLowComment, iu: mediumLowDoc, iv: mediumLowNestedComment, iw: mediumLowNestedDoc, ix: mediumLowNestedProduction, iy: mediumLowNestedTest, iz: mediumLowNeutralCode, iA: mediumLowNeutralComment, iB: mediumLowNeutralDoc, iC: mediumLowPlainComment, iD: mediumLowPlainDoc, iE: mediumLowPlainProduction, iF: mediumLowPlainTest, iG: mediumLowPoints, iH: mediumLowProduction, iI: mediumLowTest, iQ: moveBranchComment, iR: moveBranchDoc, iS: moveBranchProduction, iT: moveBranchTest, iU: moveComment, iV: moveDoc, iW: moveNestedComment, iX: moveNestedDoc, iY: moveNestedProduction, iZ: moveNestedTest, i_: moveNeutralCode, i$: moveNeutralComment, i0: moveNeutralDoc, i1: movePlainComment, i2: movePlainDoc, i3: movePlainProduction, i4: movePlainTest, i5: movePoints, i6: moveProduction, i7: moveTest, i8: movedLines, i9: movedLinesCrossPr, jf: newBranchComment, jg: newBranchDoc, jh: newBranchProduction, ji: newBranchTest, jj: newComment, jk: newDoc, jl: newNestedComment, jm: newNestedDoc, jn: newNestedProduction, jo: newNestedTest, jp: newNeutralCode, jq: newNeutralComment, jr: newNeutralDoc, js: newPlainComment, jt: newPlainDoc, ju: newPlainProduction, jv: newPlainTest, jw: newPoints, jx: newProduction, jy: newTest, jS: prTouchedLines, jY: productionPoints, j1: removedPoints, kp: testPoints, kE: traceabilityAddedRemovedCount, kF: traceabilityPoints, kG: traceabilityRelocatedCount};
																																																																																																																																																																												};
																																																																																																																																																																											};
																																																																																																																																																																										};
																																																																																																																																																																									};
																																																																																																																																																																								};
																																																																																																																																																																							};
																																																																																																																																																																						};
																																																																																																																																																																					};
																																																																																																																																																																				};
																																																																																																																																																																			};
																																																																																																																																																																		};
																																																																																																																																																																	};
																																																																																																																																																																};
																																																																																																																																																															};
																																																																																																																																																														};
																																																																																																																																																													};
																																																																																																																																																												};
																																																																																																																																																											};
																																																																																																																																																										};
																																																																																																																																																									};
																																																																																																																																																								};
																																																																																																																																																							};
																																																																																																																																																						};
																																																																																																																																																					};
																																																																																																																																																				};
																																																																																																																																																			};
																																																																																																																																																		};
																																																																																																																																																	};
																																																																																																																																																};
																																																																																																																																															};
																																																																																																																																														};
																																																																																																																																													};
																																																																																																																																												};
																																																																																																																																											};
																																																																																																																																										};
																																																																																																																																									};
																																																																																																																																								};
																																																																																																																																							};
																																																																																																																																						};
																																																																																																																																					};
																																																																																																																																				};
																																																																																																																																			};
																																																																																																																																		};
																																																																																																																																	};
																																																																																																																																};
																																																																																																																															};
																																																																																																																														};
																																																																																																																													};
																																																																																																																												};
																																																																																																																											};
																																																																																																																										};
																																																																																																																									};
																																																																																																																								};
																																																																																																																							};
																																																																																																																						};
																																																																																																																					};
																																																																																																																				};
																																																																																																																			};
																																																																																																																		};
																																																																																																																	};
																																																																																																																};
																																																																																																															};
																																																																																																														};
																																																																																																													};
																																																																																																												};
																																																																																																											};
																																																																																																										};
																																																																																																									};
																																																																																																								};
																																																																																																							};
																																																																																																						};
																																																																																																					};
																																																																																																				};
																																																																																																			};
																																																																																																		};
																																																																																																	};
																																																																																																};
																																																																																															};
																																																																																														};
																																																																																													};
																																																																																												};
																																																																																											};
																																																																																										};
																																																																																									};
																																																																																								};
																																																																																							};
																																																																																						};
																																																																																					};
																																																																																				};
																																																																																			};
																																																																																		};
																																																																																	};
																																																																																};
																																																																															};
																																																																														};
																																																																													};
																																																																												};
																																																																											};
																																																																										};
																																																																									};
																																																																								};
																																																																							};
																																																																						};
																																																																					};
																																																																				};
																																																																			};
																																																																		};
																																																																	};
																																																																};
																																																															};
																																																														};
																																																													};
																																																												};
																																																											};
																																																										};
																																																									};
																																																								};
																																																							};
																																																						};
																																																					};
																																																				};
																																																			};
																																																		};
																																																	};
																																																};
																																															};
																																														};
																																													};
																																												};
																																											};
																																										};
																																									};
																																								};
																																							};
																																						};
																																					};
																																				};
																																			};
																																		};
																																	};
																																};
																															};
																														};
																													};
																												};
																											};
																										};
																									};
																								};
																							};
																						};
																					};
																				};
																			};
																		};
																	};
																};
															};
														};
													};
												};
											};
										};
									};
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
var $author$project$Generated$Types$dashboardPrScanStatsDecoder = A2(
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
				A2($elm$json$Json$Decode$field, 'scanned_at', $elm$json$Json$Decode$string));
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
				$elm$json$Json$Decode$succeed($author$project$Generated$Types$DashboardPrScanStats)))));
var $author$project$Generated$Types$dashboardPrRowDecoder = A2(
	$elm$json$Json$Decode$andThen,
	function (x) {
		return A2(
			$elm$json$Json$Decode$map,
			x,
			A2($elm$json$Json$Decode$field, 'overlay', $author$project$Generated$Types$dashboardPrOverlayDecoder));
	},
	A2(
		$elm$json$Json$Decode$andThen,
		function (x) {
			return A2(
				$elm$json$Json$Decode$map,
				x,
				A2($elm$json$Json$Decode$field, 'scan', $author$project$Generated$Types$dashboardPrScanStatsDecoder));
		},
		A2(
			$elm$json$Json$Decode$andThen,
			function (x) {
				return A2(
					$elm$json$Json$Decode$map,
					x,
					A2($elm$json$Json$Decode$field, 'lifecycle', $author$project$Generated$Types$dashboardPrLifecycleDecoder));
			},
			A2(
				$elm$json$Json$Decode$andThen,
				function (x) {
					return A2(
						$elm$json$Json$Decode$map,
						x,
						A2($elm$json$Json$Decode$field, 'identity', $author$project$Generated$Types$dashboardPrIdentityDecoder));
				},
				A2(
					$elm$json$Json$Decode$andThen,
					function (x) {
						return A2(
							$elm$json$Json$Decode$map,
							x,
							A2($elm$json$Json$Decode$field, 'workspace', $elm$json$Json$Decode$string));
					},
					$elm$json$Json$Decode$succeed($author$project$Generated$Types$DashboardPrRow))))));
var $author$project$DashboardMain$fetchRowsFor = F2(
	function (page, stateFilter) {
		var query = function () {
			var _v0 = _Utils_Tuple2(page, stateFilter);
			switch (_v0.a) {
				case 0:
					var _v1 = _v0.a;
					return '?state=open';
				case 1:
					if (!_v0.b.$) {
						var _v2 = _v0.a;
						var s = _v0.b.a;
						return '?state=' + s;
					} else {
						var _v3 = _v0.a;
						var _v4 = _v0.b;
						return '';
					}
				default:
					var _v5 = _v0.a;
					return '';
			}
		}();
		return $elm$http$Http$get(
			{
				dU: A2(
					$elm$http$Http$expectJson,
					$author$project$DashboardMain$GotRows,
					$elm$json$Json$Decode$list($author$project$Generated$Types$dashboardPrRowDecoder)),
				fw: '/api/prs' + query
			});
	});
var $author$project$DashboardMain$loadPage = F3(
	function (page, stateFilter, bucket) {
		if (page === 2) {
			return $elm$core$Platform$Cmd$batch(
				_List_fromArray(
					[
						$author$project$DashboardMain$fetchMonthlyTrend,
						$author$project$DashboardMain$fetchLocTrend(bucket)
					]));
		} else {
			return A2($author$project$DashboardMain$fetchRowsFor, page, stateFilter);
		}
	});
var $elm$core$Platform$Cmd$map = _Platform_map;
var $elm$core$Platform$Cmd$none = $elm$core$Platform$Cmd$batch(_List_Nil);
var $author$project$DashboardMain$Board = 0;
var $author$project$DashboardMain$History = 1;
var $author$project$DashboardMain$pageFromFlag = function (s) {
	switch (s) {
		case 'history':
			return 1;
		case 'trends':
			return 2;
		default:
			return 0;
	}
};
var $author$project$DashboardMain$init = function (flags) {
	var page = $author$project$DashboardMain$pageFromFlag(flags.Q);
	var _v0 = $author$project$Dashboard$Scan$init;
	var scan = _v0.a;
	var scanCmd = _v0.b;
	return _Utils_Tuple2(
		{
			I: flags.I,
			bs: $author$project$DashboardMain$Loading,
			bt: $author$project$DashboardMain$Loading,
			Q: page,
			bw: $elm$core$Maybe$Nothing,
			aS: $author$project$DashboardMain$RescanIdle,
			R: $author$project$DashboardMain$Loading,
			aU: false,
			aV: $author$project$DashboardMain$SaveIdle,
			af: scan,
			by: false,
			b0: false,
			cW: flags.c0,
			au: flags.au,
			bz: $author$project$Table$init,
			aY: A2($author$project$Modern$Theme$initial, flags.cM, flags.cX),
			aE: $author$project$DashboardMain$Loading,
			aF: $author$project$WeightsPanel$init,
			a1: flags.a1
		},
		$elm$core$Platform$Cmd$batch(
			_List_fromArray(
				[
					A3($author$project$DashboardMain$loadPage, page, flags.au, flags.I),
					(page === 2) ? $elm$core$Platform$Cmd$none : $author$project$DashboardMain$fetchWeights,
					A2($elm$core$Platform$Cmd$map, $author$project$DashboardMain$ScanMsg, scanCmd)
				])));
};
var $author$project$DashboardMain$CheckVersion = {$: 7};
var $elm$core$Basics$always = F2(
	function (a, _v0) {
		return a;
	});
var $elm$time$Time$Every = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$time$Time$State = F2(
	function (taggers, processes) {
		return {eK: processes, fg: taggers};
	});
var $elm$time$Time$init = $elm$core$Task$succeed(
	A2($elm$time$Time$State, $elm$core$Dict$empty, $elm$core$Dict$empty));
var $elm$time$Time$addMySub = F2(
	function (_v0, state) {
		var interval = _v0.a;
		var tagger = _v0.b;
		var _v1 = A2($elm$core$Dict$get, interval, state);
		if (_v1.$ === 1) {
			return A3(
				$elm$core$Dict$insert,
				interval,
				_List_fromArray(
					[tagger]),
				state);
		} else {
			var taggers = _v1.a;
			return A3(
				$elm$core$Dict$insert,
				interval,
				A2($elm$core$List$cons, tagger, taggers),
				state);
		}
	});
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
var $elm$time$Time$Name = function (a) {
	return {$: 0, a: a};
};
var $elm$time$Time$Offset = function (a) {
	return {$: 1, a: a};
};
var $elm$time$Time$Zone = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$time$Time$customZone = $elm$time$Time$Zone;
var $elm$time$Time$setInterval = _Time_setInterval;
var $elm$time$Time$spawnHelp = F3(
	function (router, intervals, processes) {
		if (!intervals.b) {
			return $elm$core$Task$succeed(processes);
		} else {
			var interval = intervals.a;
			var rest = intervals.b;
			var spawnTimer = $elm$core$Process$spawn(
				A2(
					$elm$time$Time$setInterval,
					interval,
					A2($elm$core$Platform$sendToSelf, router, interval)));
			var spawnRest = function (id) {
				return A3(
					$elm$time$Time$spawnHelp,
					router,
					rest,
					A3($elm$core$Dict$insert, interval, id, processes));
			};
			return A2($elm$core$Task$andThen, spawnRest, spawnTimer);
		}
	});
var $elm$time$Time$onEffects = F3(
	function (router, subs, _v0) {
		var processes = _v0.eK;
		var rightStep = F3(
			function (_v6, id, _v7) {
				var spawns = _v7.a;
				var existing = _v7.b;
				var kills = _v7.c;
				return _Utils_Tuple3(
					spawns,
					existing,
					A2(
						$elm$core$Task$andThen,
						function (_v5) {
							return kills;
						},
						$elm$core$Process$kill(id)));
			});
		var newTaggers = A3($elm$core$List$foldl, $elm$time$Time$addMySub, $elm$core$Dict$empty, subs);
		var leftStep = F3(
			function (interval, taggers, _v4) {
				var spawns = _v4.a;
				var existing = _v4.b;
				var kills = _v4.c;
				return _Utils_Tuple3(
					A2($elm$core$List$cons, interval, spawns),
					existing,
					kills);
			});
		var bothStep = F4(
			function (interval, taggers, id, _v3) {
				var spawns = _v3.a;
				var existing = _v3.b;
				var kills = _v3.c;
				return _Utils_Tuple3(
					spawns,
					A3($elm$core$Dict$insert, interval, id, existing),
					kills);
			});
		var _v1 = A6(
			$elm$core$Dict$merge,
			leftStep,
			bothStep,
			rightStep,
			newTaggers,
			processes,
			_Utils_Tuple3(
				_List_Nil,
				$elm$core$Dict$empty,
				$elm$core$Task$succeed(0)));
		var spawnList = _v1.a;
		var existingDict = _v1.b;
		var killTask = _v1.c;
		return A2(
			$elm$core$Task$andThen,
			function (newProcesses) {
				return $elm$core$Task$succeed(
					A2($elm$time$Time$State, newTaggers, newProcesses));
			},
			A2(
				$elm$core$Task$andThen,
				function (_v2) {
					return A3($elm$time$Time$spawnHelp, router, spawnList, existingDict);
				},
				killTask));
	});
var $elm$time$Time$Posix = $elm$core$Basics$identity;
var $elm$time$Time$millisToPosix = $elm$core$Basics$identity;
var $elm$time$Time$now = _Time_now($elm$time$Time$millisToPosix);
var $elm$time$Time$onSelfMsg = F3(
	function (router, interval, state) {
		var _v0 = A2($elm$core$Dict$get, interval, state.fg);
		if (_v0.$ === 1) {
			return $elm$core$Task$succeed(state);
		} else {
			var taggers = _v0.a;
			var tellTaggers = function (time) {
				return $elm$core$Task$sequence(
					A2(
						$elm$core$List$map,
						function (tagger) {
							return A2(
								$elm$core$Platform$sendToApp,
								router,
								tagger(time));
						},
						taggers));
			};
			return A2(
				$elm$core$Task$andThen,
				function (_v1) {
					return $elm$core$Task$succeed(state);
				},
				A2($elm$core$Task$andThen, tellTaggers, $elm$time$Time$now));
		}
	});
var $elm$core$Basics$composeL = F3(
	function (g, f, x) {
		return g(
			f(x));
	});
var $elm$time$Time$subMap = F2(
	function (f, _v0) {
		var interval = _v0.a;
		var tagger = _v0.b;
		return A2(
			$elm$time$Time$Every,
			interval,
			A2($elm$core$Basics$composeL, f, tagger));
	});
_Platform_effectManagers['Time'] = _Platform_createManager($elm$time$Time$init, $elm$time$Time$onEffects, $elm$time$Time$onSelfMsg, 0, $elm$time$Time$subMap);
var $elm$time$Time$subscription = _Platform_leaf('Time');
var $elm$time$Time$every = F2(
	function (interval, tagger) {
		return $elm$time$Time$subscription(
			A2($elm$time$Time$Every, interval, tagger));
	});
var $author$project$DashboardMain$subscriptions = function (_v0) {
	return A2(
		$elm$time$Time$every,
		15000,
		$elm$core$Basics$always($author$project$DashboardMain$CheckVersion));
};
var $author$project$DashboardMain$LoadFailed = function (a) {
	return {$: 2, a: a};
};
var $author$project$DashboardMain$Loaded = function (a) {
	return {$: 1, a: a};
};
var $author$project$DashboardMain$RescanDone = function (a) {
	return {$: 2, a: a};
};
var $author$project$DashboardMain$RescanRunning = function (a) {
	return {$: 1, a: a};
};
var $author$project$DashboardMain$SaveFailed = function (a) {
	return {$: 3, a: a};
};
var $author$project$DashboardMain$SaveSaving = {$: 1};
var $author$project$DashboardMain$SaveSucceeded = function (a) {
	return {$: 2, a: a};
};
var $author$project$DashboardMain$TableMsg = function (a) {
	return {$: 1, a: a};
};
var $author$project$DashboardMain$GotVersion = function (a) {
	return {$: 8, a: a};
};
var $author$project$DashboardMain$versionDecoder = A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string);
var $author$project$DashboardMain$checkVersion = $elm$http$Http$get(
	{
		dU: A2($elm$http$Http$expectJson, $author$project$DashboardMain$GotVersion, $author$project$DashboardMain$versionDecoder),
		fw: '/api/version'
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
var $author$project$WeightsPanel$effectiveBuckets = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.a7);
	});
var $author$project$WeightsPanel$effectiveComplexity = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.aO);
	});
var $author$project$WeightsPanel$effectiveContentFactors = F2(
	function (reportDefaults, state) {
		return A2($elm$core$Maybe$withDefault, reportDefaults, state.aP);
	});
var $author$project$WeightsPanel$effectiveCopyMatchThreshold = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.a8);
	});
var $author$project$WeightsPanel$effectiveMoveMatchThreshold = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.a9);
	});
var $author$project$WeightsPanel$effectiveTraceabilityWeight = F2(
	function (reportDefault, state) {
		return A2($elm$core$Maybe$withDefault, reportDefault, state.ba);
	});
var $author$project$DashboardMain$effectiveEffortWeights = F2(
	function (w, panel) {
		return _Utils_update(
			w,
			{
				bK: A2($author$project$WeightsPanel$effectiveBuckets, w.bK, panel),
				cd: A2($author$project$WeightsPanel$effectiveComplexity, w.cd, panel),
				bL: A2($author$project$WeightsPanel$effectiveContentFactors, w.bL, panel),
				ce: function () {
					var copyDetect = w.ce;
					return _Utils_update(
						copyDetect,
						{
							cf: A2($author$project$WeightsPanel$effectiveCopyMatchThreshold, copyDetect.cf, panel)
						});
				}(),
				cC: function () {
					var moveDetect = w.cC;
					return _Utils_update(
						moveDetect,
						{
							cD: A2($author$project$WeightsPanel$effectiveMoveMatchThreshold, moveDetect.cD, panel)
						});
				}(),
				b4: function () {
					var traceability = w.b4;
					return _Utils_update(
						traceability,
						{
							b5: A2($author$project$WeightsPanel$effectiveTraceabilityWeight, traceability.b5, panel)
						});
				}()
			});
	});
var $elm$core$Basics$ge = _Utils_ge;
var $author$project$DashboardMain$httpErrorToString = function (err) {
	switch (err.$) {
		case 0:
			var u = err.a;
			return 'bad URL: ' + u;
		case 1:
			return 'request timed out';
		case 2:
			return 'network error';
		case 3:
			var code = err.a;
			return 'server returned ' + $elm$core$String$fromInt(code);
		default:
			var body = err.a;
			return 'bad response: ' + body;
	}
};
var $elm$core$Basics$neq = _Utils_notEqual;
var $elm$core$Basics$not = _Basics_not;
var $author$project$DashboardMain$GotPatchResult = function (a) {
	return {$: 5, a: a};
};
var $elm$http$Http$jsonBody = function (value) {
	return A2(
		_Http_pair,
		'application/json',
		A2($elm$json$Json$Encode$encode, 0, value));
};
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
var $elm$url$Url$percentEncode = _Url_percentEncode;
var $elm$json$Json$Encode$string = _Json_wrap;
var $author$project$DashboardMain$patchField = F5(
	function (workspace, repo, prId, field, value) {
		return $elm$http$Http$request(
			{
				dg: $elm$http$Http$jsonBody(
					$elm$json$Json$Encode$object(
						_List_fromArray(
							[
								_Utils_Tuple2(
								field,
								$elm$json$Json$Encode$string(value))
							]))),
				dU: A2($elm$http$Http$expectJson, $author$project$DashboardMain$GotPatchResult, $author$project$Generated$Types$dashboardPrRowDecoder),
				d4: _List_Nil,
				ej: 'PATCH',
				fn: $elm$core$Maybe$Nothing,
				fu: $elm$core$Maybe$Nothing,
				fw: '/api/prs/' + ($elm$url$Url$percentEncode(workspace) + ('/' + ($elm$url$Url$percentEncode(repo) + ('/' + $elm$core$String$fromInt(prId)))))
			});
	});
var $author$project$DashboardMain$GotRescanResult = function (a) {
	return {$: 14, a: a};
};
var $elm$json$Json$Encode$float = _Json_wrap;
var $author$project$Generated$Types$bucketWeightsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'bucket_formatting',
				$elm$json$Json$Encode$float(struct.dj)),
				_Utils_Tuple2(
				'bucket_low',
				$elm$json$Json$Encode$float(struct.dl)),
				_Utils_Tuple2(
				'bucket_medium_low',
				$elm$json$Json$Encode$float(struct.dn)),
				_Utils_Tuple2(
				'bucket_medium_high',
				$elm$json$Json$Encode$float(struct.dm)),
				_Utils_Tuple2(
				'bucket_high',
				$elm$json$Json$Encode$float(struct.dk)),
				_Utils_Tuple2(
				'bucket_move',
				$elm$json$Json$Encode$float(struct.$7)),
				_Utils_Tuple2(
				'bucket_copy',
				$elm$json$Json$Encode$float(struct.di)),
				_Utils_Tuple2(
				'bucket_new',
				$elm$json$Json$Encode$float(struct.dp)),
				_Utils_Tuple2(
				'threshold_low',
				$elm$json$Json$Encode$float(struct.fk)),
				_Utils_Tuple2(
				'threshold_medium_low',
				$elm$json$Json$Encode$float(struct.fm)),
				_Utils_Tuple2(
				'threshold_medium_high',
				$elm$json$Json$Encode$float(struct.fl))
			]));
};
var $author$project$Generated$Types$complexityWeightsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'complexity_plain',
				$elm$json$Json$Encode$float(struct.dw)),
				_Utils_Tuple2(
				'complexity_branch',
				$elm$json$Json$Encode$float(struct.dt)),
				_Utils_Tuple2(
				'complexity_nested',
				$elm$json$Json$Encode$float(struct.dv)),
				_Utils_Tuple2(
				'complexity_cap',
				$elm$json$Json$Encode$float(struct.du)),
				_Utils_Tuple2(
				'tokens_per_unit',
				$elm$json$Json$Encode$float(struct.fq))
			]));
};
var $author$project$Generated$Types$contentFactorsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'factor_production',
				$elm$json$Json$Encode$float(struct.gG)),
				_Utils_Tuple2(
				'factor_test',
				$elm$json$Json$Encode$float(struct.gH)),
				_Utils_Tuple2(
				'factor_comment',
				$elm$json$Json$Encode$float(struct.dX)),
				_Utils_Tuple2(
				'factor_doc',
				$elm$json$Json$Encode$float(struct.dY)),
				_Utils_Tuple2(
				'factor_blank',
				$elm$json$Json$Encode$float(struct.dW)),
				_Utils_Tuple2(
				'removed_content_weight',
				$elm$json$Json$Encode$float(struct.eS))
			]));
};
var $elm$json$Json$Encode$int = _Json_wrap;
var $author$project$Generated$Types$copyDetectParamsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'copy_detect_shingle_size',
				$elm$json$Json$Encode$int(struct.dC)),
				_Utils_Tuple2(
				'copy_detect_minhash_count',
				$elm$json$Json$Encode$int(struct.dB)),
				_Utils_Tuple2(
				'copy_detect_lsh_bands',
				$elm$json$Json$Encode$int(struct.dx)),
				_Utils_Tuple2(
				'copy_detect_lsh_rows',
				$elm$json$Json$Encode$int(struct.dy)),
				_Utils_Tuple2(
				'copy_detect_min_tokens',
				$elm$json$Json$Encode$int(struct.dA)),
				_Utils_Tuple2(
				'copy_detect_match_threshold',
				$elm$json$Json$Encode$float(struct.cf)),
				_Utils_Tuple2(
				'copy_detect_max_tree_files',
				$elm$json$Json$Encode$int(struct.dz))
			]));
};
var $author$project$Generated$Types$crossPrMoveDetectParamsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'cross_pr_move_match_threshold',
				$elm$json$Json$Encode$float(struct.dH)),
				_Utils_Tuple2(
				'cross_pr_move_min_tokens',
				$elm$json$Json$Encode$int(struct.dK)),
				_Utils_Tuple2(
				'cross_pr_move_min_distinct_tokens',
				$elm$json$Json$Encode$int(struct.dJ)),
				_Utils_Tuple2(
				'cross_pr_move_candidate_budget',
				$elm$json$Json$Encode$int(struct.dG)),
				_Utils_Tuple2(
				'cross_pr_move_max_days',
				$elm$json$Json$Encode$int(struct.dI))
			]));
};
var $author$project$Generated$Types$moveDetectParamsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'move_match_threshold',
				$elm$json$Json$Encode$float(struct.cD)),
				_Utils_Tuple2(
				'move_min_tokens',
				$elm$json$Json$Encode$int(struct.et)),
				_Utils_Tuple2(
				'move_min_distinct_tokens',
				$elm$json$Json$Encode$int(struct.es)),
				_Utils_Tuple2(
				'move_candidate_budget',
				$elm$json$Json$Encode$int(struct.er))
			]));
};
var $elm$json$Json$Encode$list = F2(
	function (func, entries) {
		return _Json_wrap(
			A3(
				$elm$core$List$foldl,
				_Json_addEntry(func),
				_Json_emptyArray(0),
				entries));
	});
var $author$project$Generated$Types$traceabilityConfigEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'traceability_weight',
				$elm$json$Json$Encode$float(struct.b5)),
				_Utils_Tuple2(
				'traceability_tag_patterns',
				$elm$json$Json$Encode$list($elm$json$Json$Encode$string)(struct.ft))
			]));
};
var $author$project$Generated$Types$effortWeightsEncoder = function (struct) {
	return $elm$json$Json$Encode$object(
		_List_fromArray(
			[
				_Utils_Tuple2(
				'buckets',
				$author$project$Generated$Types$bucketWeightsEncoder(struct.bK)),
				_Utils_Tuple2(
				'move_detect',
				$author$project$Generated$Types$moveDetectParamsEncoder(struct.cC)),
				_Utils_Tuple2(
				'cross_pr_move',
				$author$project$Generated$Types$crossPrMoveDetectParamsEncoder(struct.dF)),
				_Utils_Tuple2(
				'copy_detect',
				$author$project$Generated$Types$copyDetectParamsEncoder(struct.ce)),
				_Utils_Tuple2(
				'complexity',
				$author$project$Generated$Types$complexityWeightsEncoder(struct.cd)),
				_Utils_Tuple2(
				'content',
				$author$project$Generated$Types$contentFactorsEncoder(struct.bL)),
				_Utils_Tuple2(
				'traceability',
				$author$project$Generated$Types$traceabilityConfigEncoder(struct.b4))
			]));
};
var $elm$http$Http$post = function (r) {
	return $elm$http$Http$request(
		{dg: r.dg, dU: r.dU, d4: _List_Nil, ej: 'POST', fn: $elm$core$Maybe$Nothing, fu: $elm$core$Maybe$Nothing, fw: r.fw});
};
var $author$project$DashboardMain$postRescan = F3(
	function (repo, prId, effective) {
		return $elm$http$Http$post(
			{
				dg: $elm$http$Http$jsonBody(
					$elm$json$Json$Encode$object(
						_List_fromArray(
							[
								_Utils_Tuple2(
								'repo',
								$elm$json$Json$Encode$string(repo)),
								_Utils_Tuple2(
								'pr_id',
								$elm$json$Json$Encode$int(prId)),
								_Utils_Tuple2(
								'weights',
								$author$project$Generated$Types$effortWeightsEncoder(effective))
							]))),
				dU: A2($elm$http$Http$expectJson, $author$project$DashboardMain$GotRescanResult, $author$project$Generated$Types$dashboardPrRowDecoder),
				fw: '/api/rescan'
			});
	});
var $author$project$DashboardMain$GotSaveWeightsResult = function (a) {
	return {$: 18, a: a};
};
var $author$project$DashboardMain$SaveWeightsResponse = F2(
	function (updatedBy, updatedAt) {
		return {b7: updatedAt, b8: updatedBy};
	});
var $author$project$DashboardMain$saveWeightsResponseDecoder = A3(
	$elm$json$Json$Decode$map2,
	$author$project$DashboardMain$SaveWeightsResponse,
	A2($elm$json$Json$Decode$field, 'updated_by', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'updated_at', $elm$json$Json$Decode$string));
var $author$project$DashboardMain$postSaveWeights = function (effective) {
	return $elm$http$Http$post(
		{
			dg: $elm$http$Http$jsonBody(
				$elm$json$Json$Encode$object(
					_List_fromArray(
						[
							_Utils_Tuple2(
							'weights',
							$author$project$Generated$Types$effortWeightsEncoder(effective))
						]))),
			dU: A2($elm$http$Http$expectJson, $author$project$DashboardMain$GotSaveWeightsResult, $author$project$DashboardMain$saveWeightsResponseDecoder),
			fw: '/api/weights/save'
		});
};
var $author$project$DashboardMain$replaceRow = F2(
	function (updated, rows) {
		if (rows.$ === 1) {
			var list = rows.a;
			return $author$project$DashboardMain$Loaded(
				A2(
					$elm$core$List$map,
					function (r) {
						return (_Utils_eq(r.t.aC, updated.t.aC) && _Utils_eq(r.t.aB, updated.t.aB)) ? updated : r;
					},
					list));
		} else {
			var other = rows;
			return other;
		}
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
var $author$project$DashboardMain$rowsForPage = F3(
	function (page, stateFilter, rows) {
		var _v0 = _Utils_Tuple2(page, stateFilter);
		if ((_v0.a === 1) && (_v0.b.$ === 1)) {
			var _v1 = _v0.a;
			var _v2 = _v0.b;
			return A2(
				$elm$core$List$filter,
				function (r) {
					return r.cv.eH !== 'open';
				},
				rows);
		} else {
			return rows;
		}
	});
var $author$project$DashboardMain$setTheme = _Platform_outgoingPort('setTheme', $elm$json$Json$Encode$string);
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
var $author$project$Dashboard$Scan$Idle = {$: 1};
var $author$project$Dashboard$Scan$Running = function (a) {
	return {$: 3, a: a};
};
var $author$project$Dashboard$Scan$Starting = {$: 2};
var $author$project$Dashboard$Scan$isActive = function (phase) {
	switch (phase.$) {
		case 2:
			return true;
		case 3:
			return true;
		default:
			return false;
	}
};
var $author$project$Dashboard$Scan$Failed = function (a) {
	return {$: 5, a: a};
};
var $author$project$Dashboard$Scan$Succeeded = function (a) {
	return {$: 4, a: a};
};
var $author$project$Dashboard$Scan$phaseFromStatus = function (status) {
	if (status.bY) {
		return $author$project$Dashboard$Scan$Running(status.eN);
	} else {
		var _v0 = status.cu;
		_v0$2:
		while (true) {
			if (!_v0.$) {
				switch (_v0.a) {
					case 'ok':
						return $author$project$Dashboard$Scan$Succeeded(status.eg);
					case 'error':
						return $author$project$Dashboard$Scan$Failed(
							A2($elm$core$Maybe$withDefault, 'Unknown error.', status.ef));
					default:
						break _v0$2;
				}
			} else {
				break _v0$2;
			}
		}
		return $author$project$Dashboard$Scan$Idle;
	}
};
var $author$project$Dashboard$Scan$Poll = function (a) {
	return {$: 2, a: a};
};
var $elm$core$Process$sleep = _Process_sleep;
var $author$project$Dashboard$Scan$pollAgain = function (state) {
	return A2(
		$elm$core$Task$perform,
		function (_v0) {
			return $author$project$Dashboard$Scan$Poll(state.ay);
		},
		$elm$core$Process$sleep(
			$author$project$Dashboard$Scan$isActive(state.E) ? 1000 : 5000));
};
var $author$project$Dashboard$Scan$Started = function (a) {
	return {$: 1, a: a};
};
var $author$project$Dashboard$Scan$requestStart = $elm$http$Http$request(
	{
		dg: $elm$http$Http$emptyBody,
		dU: A2(
			$elm$http$Http$expectStringResponse,
			$author$project$Dashboard$Scan$Started,
			function (response) {
				switch (response.$) {
					case 4:
						return $elm$core$Result$Ok(0);
					case 3:
						var meta = response.a;
						var body = response.b;
						return (meta.fa === 409) ? $elm$core$Result$Ok(0) : $elm$core$Result$Err(
							'HTTP ' + ($elm$core$String$fromInt(meta.fa) + (': ' + body)));
					case 0:
						var url = response.a;
						return $elm$core$Result$Err('Invalid scan URL: ' + url);
					case 1:
						return $elm$core$Result$Err('The request timed out.');
					default:
						return $elm$core$Result$Err('Could not reach the server.');
				}
			}),
		d4: _List_Nil,
		ej: 'POST',
		fn: $elm$core$Maybe$Just(8000),
		fu: $elm$core$Maybe$Nothing,
		fw: '/api/scan'
	});
var $author$project$Dashboard$Scan$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				return $author$project$Dashboard$Scan$isActive(state.E) ? _Utils_Tuple3(state, $elm$core$Platform$Cmd$none, false) : _Utils_Tuple3(
					_Utils_update(
						state,
						{a4: false, ay: state.ay + 1, E: $author$project$Dashboard$Scan$Starting, aX: $elm$core$Maybe$Nothing}),
					$author$project$Dashboard$Scan$requestStart,
					false);
			case 1:
				var result = msg.a;
				var next = function () {
					if (!result.$) {
						return _Utils_update(
							state,
							{
								E: $author$project$Dashboard$Scan$Running($elm$core$Maybe$Nothing)
							});
					} else {
						var error = result.a;
						return _Utils_update(
							state,
							{
								E: $author$project$Dashboard$Scan$Idle,
								aX: $elm$core$Maybe$Just(error)
							});
					}
				}();
				return _Utils_Tuple3(
					next,
					$author$project$Dashboard$Scan$requestStatus(next.ay),
					false);
			case 2:
				var generation = msg.a;
				return _Utils_eq(generation, state.ay) ? _Utils_Tuple3(
					state,
					$author$project$Dashboard$Scan$requestStatus(generation),
					false) : _Utils_Tuple3(state, $elm$core$Platform$Cmd$none, false);
			default:
				var generation = msg.a;
				var result = msg.b;
				if (!_Utils_eq(generation, state.ay)) {
					return _Utils_Tuple3(state, $elm$core$Platform$Cmd$none, false);
				} else {
					if (result.$ === 1) {
						var next = _Utils_update(
							state,
							{
								a4: true,
								E: _Utils_eq(state.E, $author$project$Dashboard$Scan$Checking) ? $author$project$Dashboard$Scan$Idle : state.E
							});
						return _Utils_Tuple3(
							next,
							$author$project$Dashboard$Scan$pollAgain(next),
							false);
					} else {
						var status = result.a;
						var refresh = (!status.bY) && (_Utils_eq(
							status.cu,
							$elm$core$Maybe$Just('ok')) && (!_Utils_eq(status.as, state.as)));
						var next = _Utils_update(
							state,
							{
								a4: false,
								as: status.as,
								E: $author$project$Dashboard$Scan$phaseFromStatus(status),
								aX: (status.bY || (!_Utils_eq(status.as, state.as))) ? $elm$core$Maybe$Nothing : state.aX
							});
						return _Utils_Tuple3(
							next,
							$author$project$Dashboard$Scan$pollAgain(next),
							refresh);
					}
				}
		}
	});
var $author$project$Table$GotFilterButtonRect = F3(
	function (a, b, c) {
		return {$: 2, a: a, b: b, c: c};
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
var $elm$core$Set$remove = F2(
	function (key, _v0) {
		var dict = _v0;
		return A2($elm$core$Dict$remove, key, dict);
	});
var $elm$core$String$toLower = _String_toLower;
var $author$project$Table$visibleValues = function (f) {
	return A2(
		$elm$core$List$filter,
		function (v) {
			return A2(
				$elm$core$String$contains,
				$elm$core$String$toLower(f.bx),
				$elm$core$String$toLower(v));
		},
		f.bJ);
};
var $author$project$Table$clearAllVisible = function (f) {
	return _Utils_update(
		f,
		{
			S: A3(
				$elm$core$List$foldl,
				$elm$core$Set$remove,
				f.S,
				$author$project$Table$visibleValues(f))
		});
};
var $elm$core$Set$empty = $elm$core$Dict$empty;
var $elm$core$Set$insert = F2(
	function (key, _v0) {
		var dict = _v0;
		return A3($elm$core$Dict$insert, key, 0, dict);
	});
var $elm$core$Set$fromList = function (list) {
	return A3($elm$core$List$foldl, $elm$core$Set$insert, $elm$core$Set$empty, list);
};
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
				aa: A2($elm$core$Maybe$map, f, state.aa)
			});
	});
var $elm$core$Basics$min = F2(
	function (x, y) {
		return (_Utils_cmp(x, y) < 0) ? x : y;
	});
var $author$project$Table$selectAllVisible = function (f) {
	return _Utils_update(
		f,
		{
			S: A3(
				$elm$core$List$foldl,
				$elm$core$Set$insert,
				f.S,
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
				S: A2($elm$core$Set$member, v, f.S) ? A2($elm$core$Set$remove, v, f.S) : A2($elm$core$Set$insert, v, f.S)
			});
	});
var $author$project$Table$update = F2(
	function (msg, state) {
		switch (msg.$) {
			case 0:
				var col = msg.a;
				var ascending = _Utils_eq(
					state.aW,
					$elm$core$Maybe$Just(col)) ? (!state.aH) : true;
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{
							aH: ascending,
							aW: $elm$core$Maybe$Just(col)
						}),
					$elm$core$Platform$Cmd$none);
			case 1:
				var col = msg.a;
				var domId = msg.b;
				var values = msg.c;
				var _v1 = state.aa;
				if (!_v1.$) {
					var f = _v1.a;
					return _Utils_eq(f.a3, col) ? _Utils_Tuple2(
						_Utils_update(
							state,
							{aa: $elm$core$Maybe$Nothing}),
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
					var top = ((el.bO.ca - el.bF.ca) + el.bO.d5) + 4;
					var left = el.bO.fC - el.bF.fC;
					var current = A2(
						$elm$core$Maybe$withDefault,
						$elm$core$Set$fromList(values),
						A2($elm$core$Dict$get, col, state.ax));
					var clampedTop = (_Utils_cmp(top + 320, el.bF.d5) > 0) ? A2($elm$core$Basics$max, 8, ((el.bO.ca - el.bF.ca) - 320) - 4) : top;
					var clampedLeft = A2(
						$elm$core$Basics$max,
						8,
						A2($elm$core$Basics$min, left, el.bF.kO - 288));
					return _Utils_Tuple2(
						_Utils_update(
							state,
							{
								aa: $elm$core$Maybe$Just(
									{
										bJ: values,
										a3: col,
										cJ: $elm$core$Maybe$Just(
											{eh: clampedLeft, fs: clampedTop}),
										bx: '',
										S: current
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
								{bx: s});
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
				var _v2 = state.aa;
				if (!_v2.$) {
					var f = _v2.a;
					var filters = _Utils_eq(
						$elm$core$Set$size(f.S),
						$elm$core$List$length(f.bJ)) ? A2($elm$core$Dict$remove, f.a3, state.ax) : A3($elm$core$Dict$insert, f.a3, f.S, state.ax);
					return _Utils_Tuple2(
						_Utils_update(
							state,
							{ax: filters, aa: $elm$core$Maybe$Nothing}),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(state, $elm$core$Platform$Cmd$none);
				}
			default:
				return _Utils_Tuple2(
					_Utils_update(
						state,
						{aa: $elm$core$Maybe$Nothing}),
					$elm$core$Platform$Cmd$none);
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
						a7: $elm$core$Maybe$Just(b)
					});
			case 1:
				var w = msg.a;
				return _Utils_update(
					state,
					{
						ba: $elm$core$Maybe$Just(w)
					});
			case 2:
				var c = msg.a;
				return _Utils_update(
					state,
					{
						aO: $elm$core$Maybe$Just(c)
					});
			case 3:
				var f = msg.a;
				return _Utils_update(
					state,
					{
						aP: $elm$core$Maybe$Just(f)
					});
			case 4:
				var t = msg.a;
				return _Utils_update(
					state,
					{
						a9: $elm$core$Maybe$Just(t)
					});
			case 5:
				var t = msg.a;
				return _Utils_update(
					state,
					{
						a8: $elm$core$Maybe$Just(t)
					});
			default:
				return _Utils_update(
					state,
					{a7: $elm$core$Maybe$Nothing, aO: $elm$core$Maybe$Nothing, aP: $elm$core$Maybe$Nothing, a8: $elm$core$Maybe$Nothing, a9: $elm$core$Maybe$Nothing, ba: $elm$core$Maybe$Nothing});
		}
	});
var $author$project$DashboardMain$update = F2(
	function (msg, model) {
		switch (msg.$) {
			case 0:
				if (!msg.a.$) {
					var rows = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								R: $author$project$DashboardMain$Loaded(
									A3($author$project$DashboardMain$rowsForPage, model.Q, model.au, rows))
							}),
						$elm$core$Platform$Cmd$none);
				} else {
					var e = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								R: $author$project$DashboardMain$LoadFailed(e)
							}),
						$elm$core$Platform$Cmd$none);
				}
			case 1:
				var tableMsg = msg.a;
				var _v1 = A2($author$project$Table$update, tableMsg, model.bz);
				var next = _v1.a;
				var cmd = _v1.b;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{bz: next}),
					A2($elm$core$Platform$Cmd$map, $author$project$DashboardMain$TableMsg, cmd));
			case 2:
				var next = $author$project$Modern$Theme$toggle(model.aY);
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{aY: next}),
					$author$project$DashboardMain$setTheme(
						$author$project$Modern$Theme$toString(next)));
			case 3:
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{by: !model.by}),
					$elm$core$Platform$Cmd$none);
			case 4:
				var repo = msg.a;
				var prId = msg.b;
				var field = msg.c;
				var value = msg.d;
				return _Utils_Tuple2(
					model,
					A5($author$project$DashboardMain$patchField, model.a1, repo, prId, field, value));
			case 5:
				if (!msg.a.$) {
					var row = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								bw: $elm$core$Maybe$Nothing,
								R: A2($author$project$DashboardMain$replaceRow, row, model.R)
							}),
						$elm$core$Platform$Cmd$none);
				} else {
					var e = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								bw: $elm$core$Maybe$Just(
									$author$project$DashboardMain$httpErrorToString(e))
							}),
						$elm$core$Platform$Cmd$none);
				}
			case 6:
				var scanMsg = msg.a;
				var _v2 = A2($author$project$Dashboard$Scan$update, scanMsg, model.af);
				var scan = _v2.a;
				var cmd = _v2.b;
				var refresh = _v2.c;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{af: scan}),
					$elm$core$Platform$Cmd$batch(
						_List_fromArray(
							[
								A2($elm$core$Platform$Cmd$map, $author$project$DashboardMain$ScanMsg, cmd),
								refresh ? A3($author$project$DashboardMain$loadPage, model.Q, model.au, model.I) : $elm$core$Platform$Cmd$none
							])));
			case 7:
				return _Utils_Tuple2(model, $author$project$DashboardMain$checkVersion);
			case 8:
				if (!msg.a.$) {
					var v = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								b0: !_Utils_eq(v, model.cW)
							}),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
				}
			case 9:
				if (!msg.a.$) {
					var rows = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								bt: $author$project$DashboardMain$Loaded(rows)
							}),
						$elm$core$Platform$Cmd$none);
				} else {
					var e = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								bt: $author$project$DashboardMain$LoadFailed(e)
							}),
						$elm$core$Platform$Cmd$none);
				}
			case 10:
				if (!msg.a.$) {
					var rows = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								bs: $author$project$DashboardMain$Loaded(rows)
							}),
						$elm$core$Platform$Cmd$none);
				} else {
					var e = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								bs: $author$project$DashboardMain$LoadFailed(e)
							}),
						$elm$core$Platform$Cmd$none);
				}
			case 11:
				if (!msg.a.$) {
					var w = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								aE: $author$project$DashboardMain$Loaded(w)
							}),
						$elm$core$Platform$Cmd$none);
				} else {
					var e = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								aE: $author$project$DashboardMain$LoadFailed(e)
							}),
						$elm$core$Platform$Cmd$none);
				}
			case 12:
				var panelMsg = msg.a;
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{
							aF: A2($author$project$WeightsPanel$update, panelMsg, model.aF)
						}),
					$elm$core$Platform$Cmd$none);
			case 13:
				var _v3 = _Utils_Tuple2(model.aE, model.R);
				if ((_v3.a.$ === 1) && (_v3.b.$ === 1)) {
					var w = _v3.a.a;
					var rows = _v3.b.a;
					var total = $elm$core$List$length(rows);
					if (!total) {
						return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
					} else {
						var effective = A2($author$project$DashboardMain$effectiveEffortWeights, w, model.aF);
						return _Utils_Tuple2(
							_Utils_update(
								model,
								{
									aS: $author$project$DashboardMain$RescanRunning(
										{cc: 0, aw: 0, b3: total})
								}),
							$elm$core$Platform$Cmd$batch(
								A2(
									$elm$core$List$map,
									function (r) {
										return A3($author$project$DashboardMain$postRescan, r.t.aC, r.t.aB, effective);
									},
									rows)));
					}
				} else {
					return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
				}
			case 14:
				var result = msg.a;
				var _v4 = model.aS;
				if (_v4.$ === 1) {
					var progress = _v4.a;
					var completedNext = progress.cc + 1;
					var _v5 = function () {
						if (!result.$) {
							var row = result.a;
							return _Utils_Tuple2(
								A2($author$project$DashboardMain$replaceRow, row, model.R),
								progress.aw);
						} else {
							return _Utils_Tuple2(model.R, progress.aw + 1);
						}
					}();
					var rowsNext = _v5.a;
					var failedNext = _v5.b;
					var stateNext = (_Utils_cmp(completedNext, progress.b3) > -1) ? $author$project$DashboardMain$RescanDone(
						{aw: failedNext, b3: progress.b3}) : $author$project$DashboardMain$RescanRunning(
						_Utils_update(
							progress,
							{cc: completedNext, aw: failedNext}));
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{aS: stateNext, R: rowsNext}),
						$elm$core$Platform$Cmd$none);
				} else {
					if (!result.$) {
						var row = result.a;
						return _Utils_Tuple2(
							_Utils_update(
								model,
								{
									R: A2($author$project$DashboardMain$replaceRow, row, model.R)
								}),
							$elm$core$Platform$Cmd$none);
					} else {
						return _Utils_Tuple2(model, $elm$core$Platform$Cmd$none);
					}
				}
			case 15:
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{aU: true}),
					$elm$core$Platform$Cmd$none);
			case 17:
				return _Utils_Tuple2(
					_Utils_update(
						model,
						{aU: false}),
					$elm$core$Platform$Cmd$none);
			case 16:
				var _v8 = model.aE;
				if (_v8.$ === 1) {
					var w = _v8.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{aU: false, aV: $author$project$DashboardMain$SaveSaving}),
						$author$project$DashboardMain$postSaveWeights(
							A2($author$project$DashboardMain$effectiveEffortWeights, w, model.aF)));
				} else {
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{aU: false}),
						$elm$core$Platform$Cmd$none);
				}
			default:
				if (!msg.a.$) {
					var resp = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								aV: $author$project$DashboardMain$SaveSucceeded(
									{b7: resp.b7, b8: resp.b8})
							}),
						$elm$core$Platform$Cmd$none);
				} else {
					var e = msg.a.a;
					return _Utils_Tuple2(
						_Utils_update(
							model,
							{
								aV: $author$project$DashboardMain$SaveFailed(
									$author$project$DashboardMain$httpErrorToString(e))
							}),
						$elm$core$Platform$Cmd$none);
				}
		}
	});
var $author$project$DashboardMain$ToggleSidebar = {$: 3};
var $author$project$DashboardMain$ToggleTheme = {$: 2};
var $elm$html$Html$Attributes$stringProperty = F2(
	function (key, string) {
		return A2(
			_VirtualDom_property,
			key,
			$elm$json$Json$Encode$string(string));
	});
var $elm$html$Html$Attributes$class = $elm$html$Html$Attributes$stringProperty('className');
var $elm$html$Html$div = _VirtualDom_node('div');
var $elm$html$Html$h2 = _VirtualDom_node('h2');
var $elm$html$Html$p = _VirtualDom_node('p');
var $elm$virtual_dom$VirtualDom$text = _VirtualDom_text;
var $elm$html$Html$text = $elm$virtual_dom$VirtualDom$text;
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
var $elm$html$Html$main_ = _VirtualDom_node('main');
var $elm$virtual_dom$VirtualDom$map = _VirtualDom_map;
var $elm$html$Html$map = $elm$virtual_dom$VirtualDom$map;
var $author$project$Modern$Shell$Link = function (a) {
	return {$: 1, a: a};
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
var $author$project$Modern$Icon$activity = $author$project$Modern$Icon$paths(
	_List_fromArray(
		['M22 12h-4l-3 9L9 3l-3 9H2']));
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
var $author$project$DashboardMain$navGroups = function (current) {
	var item = F4(
		function (page, label, icon, href) {
			return {
				gr: _Utils_eq(page, current),
				hv: icon,
				J: label,
				kn: $author$project$Modern$Shell$Link(href)
			};
		});
	return _List_fromArray(
		[
			_Utils_Tuple2(
			'Dashboard',
			_List_fromArray(
				[
					A4(item, 0, 'Board', $author$project$Modern$Icon$dashboard, '/'),
					A4(item, 1, 'History', $author$project$Modern$Icon$pullRequest, '/history'),
					A4(item, 2, 'Trends', $author$project$Modern$Icon$activity, '/trends')
				]))
		]);
};
var $elm$virtual_dom$VirtualDom$attribute = F2(
	function (key, value) {
		return A2(
			_VirtualDom_attribute,
			_VirtualDom_noOnOrFormAction(key),
			_VirtualDom_noJavaScriptOrHtmlUri(value));
	});
var $elm$html$Html$Attributes$attribute = $elm$virtual_dom$VirtualDom$attribute;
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
var $author$project$Dashboard$Scan$Start = {$: 0};
var $elm$html$Html$button = _VirtualDom_node('button');
var $elm$json$Json$Encode$bool = _Json_wrap;
var $elm$html$Html$Attributes$boolProperty = F2(
	function (key, bool) {
		return A2(
			_VirtualDom_property,
			key,
			$elm$json$Json$Encode$bool(bool));
	});
var $elm$html$Html$Attributes$disabled = $elm$html$Html$Attributes$boolProperty('disabled');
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
var $elm$html$Html$Attributes$type_ = $elm$html$Html$Attributes$stringProperty('type');
var $elm$core$Basics$negate = function (n) {
	return -n;
};
var $elm$core$Basics$abs = function (n) {
	return (n < 0) ? (-n) : n;
};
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
var $author$project$Modern$Format$int = function (n) {
	var digits = $elm$core$String$fromInt(
		$elm$core$Basics$abs(n));
	var grouped = $author$project$Modern$Format$groupThousands(digits);
	return (n < 0) ? ('−' + grouped) : grouped;
};
var $elm$virtual_dom$VirtualDom$node = function (tag) {
	return _VirtualDom_node(
		_VirtualDom_noScript(tag));
};
var $elm$html$Html$node = $elm$virtual_dom$VirtualDom$node;
var $author$project$Dashboard$Scan$viewProgress = F2(
	function (label, progress) {
		var knownTotal = function (p) {
			return (p.b3 > 0) ? $elm$core$Maybe$Just(p) : $elm$core$Maybe$Nothing;
		};
		var _v0 = function () {
			var _v1 = A2($elm$core$Maybe$andThen, knownTotal, progress);
			if (!_v1.$) {
				var p = _v1.a;
				return _Utils_Tuple2(
					label + (' ' + ($author$project$Modern$Format$int(p.cc) + (' of ' + ($author$project$Modern$Format$int(p.b3) + ' repository passes complete.')))),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$Attributes$attribute,
							'max',
							$elm$core$String$fromInt(p.b3)),
							A2(
							$elm$html$Html$Attributes$attribute,
							'value',
							$elm$core$String$fromInt(p.cc))
						]));
			} else {
				return _Utils_Tuple2(label, _List_Nil);
			}
		}();
		var description = _v0.a;
		var barAttrs = _v0.b;
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('scan-progress')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							A2($elm$html$Html$Attributes$attribute, 'role', 'status')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(description)
						])),
					A3(
					$elm$html$Html$node,
					'progress',
					A2(
						$elm$core$List$cons,
						A2($elm$html$Html$Attributes$attribute, 'aria-label', label),
						barAttrs),
					_List_Nil)
				]));
	});
var $author$project$Dashboard$Scan$viewPhase = function (phase) {
	switch (phase.$) {
		case 0:
			return _List_Nil;
		case 1:
			return _List_Nil;
		case 2:
			return _List_fromArray(
				[
					A2($author$project$Dashboard$Scan$viewProgress, 'Starting scan…', $elm$core$Maybe$Nothing)
				]);
		case 3:
			var progress = phase.a;
			return _List_fromArray(
				[
					function () {
					if (progress.$ === 1) {
						return A2($author$project$Dashboard$Scan$viewProgress, 'Scan in progress…', $elm$core$Maybe$Nothing);
					} else {
						var p = progress.a;
						var _v2 = p.E;
						switch (_v2) {
							case 'preparing':
								return A2($author$project$Dashboard$Scan$viewProgress, 'Preparing scan…', $elm$core$Maybe$Nothing);
							case 'merged_closed':
								return A2(
									$author$project$Dashboard$Scan$viewProgress,
									'Scanning merged and closed pull requests…',
									$elm$core$Maybe$Just(p));
							case 'building_history':
								return A2($author$project$Dashboard$Scan$viewProgress, 'Preparing history…', $elm$core$Maybe$Nothing);
							case 'open':
								return A2(
									$author$project$Dashboard$Scan$viewProgress,
									'Scanning open pull requests…',
									$elm$core$Maybe$Just(p));
							case 'saving':
								return A2($author$project$Dashboard$Scan$viewProgress, 'Saving scan results…', $elm$core$Maybe$Nothing);
							default:
								return A2($author$project$Dashboard$Scan$viewProgress, 'Scan in progress…', $elm$core$Maybe$Nothing);
						}
					}
				}()
				]);
		case 4:
			var count = phase.a;
			return _List_fromArray(
				[
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							A2($elm$html$Html$Attributes$attribute, 'role', 'status')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							function () {
								if (!count.$) {
									var n = count.a;
									return 'Scan complete. ' + ($author$project$Modern$Format$int(n) + ' pull requests saved.');
								} else {
									return 'Scan complete.';
								}
							}())
						]))
				]);
		default:
			var error = phase.a;
			return _List_fromArray(
				[
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('callout warn'),
							A2($elm$html$Html$Attributes$attribute, 'role', 'alert')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Last scan failed: ' + error)
						]))
				]);
	}
};
var $author$project$Dashboard$Scan$view = F2(
	function (canStart, state) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('dashboard-scan no-print')
				]),
			_Utils_ap(
				canStart ? _List_fromArray(
					[
						A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$type_('button'),
								$elm$html$Html$Attributes$class('btn primary'),
								$elm$html$Html$Attributes$disabled(
								$author$project$Dashboard$Scan$isActive(state.E) || _Utils_eq(state.E, $author$project$Dashboard$Scan$Checking)),
								$elm$html$Html$Events$onClick($author$project$Dashboard$Scan$Start)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Refresh')
							]))
					]) : _List_Nil,
				_Utils_ap(
					$author$project$Dashboard$Scan$viewPhase(state.E),
					_Utils_ap(
						state.a4 ? _List_fromArray(
							[
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted'),
										A2($elm$html$Html$Attributes$attribute, 'role', 'status')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Scan status unavailable. Retrying…')
									]))
							]) : _List_Nil,
						function () {
							var _v0 = state.aX;
							if (!_v0.$) {
								var error = _v0.a;
								return _List_fromArray(
									[
										A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('callout warn'),
												A2($elm$html$Html$Attributes$attribute, 'role', 'alert')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Could not start scan: ' + error)
											]))
									]);
							} else {
								return _List_Nil;
							}
						}()))));
	});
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
var $elm$html$Html$h1 = _VirtualDom_node('h1');
var $elm$html$Html$header = _VirtualDom_node('header');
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
var $elm$html$Html$nav = _VirtualDom_node('nav');
var $elm$html$Html$a = _VirtualDom_node('a');
var $elm$html$Html$Attributes$href = function (url) {
	return A2(
		$elm$html$Html$Attributes$stringProperty,
		'href',
		_VirtualDom_noJavaScriptUri(url));
};
var $elm$html$Html$span = _VirtualDom_node('span');
var $elm$html$Html$Attributes$title = $elm$html$Html$Attributes$stringProperty('title');
var $elm$svg$Svg$Attributes$fill = _VirtualDom_attribute('fill');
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
			$author$project$Modern$Icon$view(item.hv),
			A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('nav-label')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(item.J)
				]))
		]);
	var attrs = _Utils_ap(
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('nav-item'),
				$elm$html$Html$Attributes$title(item.J),
				A2($elm$html$Html$Attributes$attribute, 'aria-label', item.J)
			]),
		item.gr ? _List_fromArray(
			[
				A2($elm$html$Html$Attributes$attribute, 'aria-current', 'page')
			]) : _List_Nil);
	var _v0 = item.kn;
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
	var toggleLabel = config.f_ ? 'Expand sidebar' : 'Collapse sidebar';
	return A2(
		$elm$html$Html$nav,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('sidebar'),
				A2($elm$html$Html$Attributes$attribute, 'aria-label', config.jc)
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
				config.g5),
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
							$elm$html$Html$Events$onClick(config.kz)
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
							_Utils_Tuple2('collapsed', config.f_)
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
													$elm$html$Html$text(config.fo)
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('sub')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(config.kj)
												]))
										]))
								])),
							content.f4,
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('top-actions')
								]),
							_Utils_ap(
								content.fG,
								_List_fromArray(
									[
										A2($author$project$Modern$Shell$themeButton, config.aY, config.kA)
									])))
						])),
					$author$project$Modern$Shell$sidebar(config),
					content.dg
				]));
	});
var $author$project$DashboardMain$filterLinks = F2(
	function (label, selected) {
		var link = function (_v0) {
			var name = _v0.a;
			var href = _v0.b;
			var value = _v0.c;
			return A2(
				$elm$html$Html$a,
				_Utils_ap(
					_List_fromArray(
						[
							$elm$html$Html$Attributes$href(href)
						]),
					_Utils_eq(value, selected) ? _List_fromArray(
						[
							A2($elm$html$Html$Attributes$attribute, 'aria-current', 'page')
						]) : _List_Nil),
				_List_fromArray(
					[
						$elm$html$Html$text(name)
					]));
		};
		return A2(
			$elm$core$Basics$composeR,
			$elm$core$List$map(link),
			$elm$html$Html$nav(
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('seg'),
						A2($elm$html$Html$Attributes$attribute, 'aria-label', label)
					])));
	});
var $author$project$DashboardMain$viewHistoryFilter = function (model) {
	return A3(
		$author$project$DashboardMain$filterLinks,
		'Pull request state',
		model.au,
		_List_fromArray(
			[
				_Utils_Tuple3('All', '/history', $elm$core$Maybe$Nothing),
				_Utils_Tuple3(
				'Merged',
				'/history?state=merged',
				$elm$core$Maybe$Just('merged')),
				_Utils_Tuple3(
				'Closed',
				'/history?state=closed',
				$elm$core$Maybe$Just('closed'))
			]));
};
var $author$project$DashboardMain$viewPatchError = function (model) {
	var _v0 = model.bw;
	if (_v0.$ === 1) {
		return $elm$html$Html$text('');
	} else {
		var e = _v0.a;
		return A2(
			$elm$html$Html$p,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('callout warn'),
					A2($elm$html$Html$Attributes$attribute, 'role', 'alert')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text('Update failed: ' + e)
				]));
	}
};
var $elm$core$List$isEmpty = function (xs) {
	if (!xs.b) {
		return true;
	} else {
		return false;
	}
};
var $author$project$DashboardMain$messageCard = function (message) {
	return A2(
		$elm$html$Html$p,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('card muted'),
				A2($elm$html$Html$Attributes$attribute, 'role', 'status')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(message)
			]));
};
var $author$project$Score$applyShapeComplexity = F2(
	function (w, g) {
		var plainMult = A2($elm$core$Basics$min, w.dw, w.du);
		var nestedMult = A2($elm$core$Basics$min, w.dv, w.du);
		var branchMult = A2($elm$core$Basics$min, w.dt, w.du);
		var combine = F3(
			function (plain, branch, nested) {
				return ((plain * plainMult) + (branch * branchMult)) + (nested * nestedMult);
			});
		return {
			ga: A3(combine, g.gj, g.f6, g.gc),
			gb: A3(combine, g.gk, g.f7, g.gd),
			go: A3(combine, g.gl, g.f8, g.ge),
			gp: A3(combine, g.gm, g.f9, g.gf),
			gP: A3(combine, g.gY, g.gL, g.gR),
			gQ: A3(combine, g.gZ, g.gM, g.gS),
			g1: A3(combine, g.g_, g.gN, g.gT),
			g2: A3(combine, g.g$, g.gO, g.gU),
			hb: A3(combine, g.hk, g.g7, g.hd),
			hc: A3(combine, g.hl, g.g8, g.he),
			hp: A3(combine, g.hm, g.g9, g.hf),
			hq: A3(combine, g.hn, g.ha, g.hg),
			hP: A3(combine, g.hY, g.hL, g.hR),
			hQ: A3(combine, g.hZ, g.hM, g.hS),
			h1: A3(combine, g.h_, g.hN, g.hT),
			h2: A3(combine, g.h$, g.hO, g.hU),
			h9: A3(combine, g.ii, g.h5, g.ib),
			ia: A3(combine, g.ij, g.h6, g.ic),
			$9: A3(combine, g.ik, g.h7, g.id),
			io: A3(combine, g.il, g.h8, g.ie),
			it: A3(combine, g.iC, g.ip, g.iv),
			iu: A3(combine, g.iD, g.iq, g.iw),
			iH: A3(combine, g.iE, g.ir, g.ix),
			iI: A3(combine, g.iF, g.is, g.iy),
			iU: A3(combine, g.i1, g.iQ, g.iW),
			iV: A3(combine, g.i2, g.iR, g.iX),
			i6: A3(combine, g.i3, g.iS, g.iY),
			i7: A3(combine, g.i4, g.iT, g.iZ),
			jj: A3(combine, g.js, g.jf, g.jl),
			jk: A3(combine, g.jt, g.jg, g.jm),
			jx: A3(combine, g.ju, g.jh, g.jn),
			jy: A3(combine, g.jv, g.ji, g.jo)
		};
	});
var $author$project$Score$breakdownPoints = F2(
	function (b, grid) {
		var testPoints = (((((((grid.g2 * b.dj) + (grid.h2 * b.dl)) + (grid.iI * b.dn)) + (grid.io * b.dm)) + (grid.hq * b.dk)) + (grid.i7 * b.$7)) + (grid.gp * b.di)) + (grid.jy * b.dp);
		var productionPoints = (((((((grid.g1 * b.dj) + (grid.h1 * b.dl)) + (grid.iH * b.dn)) + (grid.$9 * b.dm)) + (grid.hp * b.dk)) + (grid.i6 * b.$7)) + (grid.go * b.di)) + (grid.jx * b.dp);
		var newPoints = (((grid.jx + grid.jy) + grid.jj) + grid.jk) * b.dp;
		var movePoints = (((grid.i6 + grid.i7) + grid.iU) + grid.iV) * b.$7;
		var mediumLowPoints = (((grid.iH + grid.iI) + grid.it) + grid.iu) * b.dn;
		var mediumHighPoints = (((grid.$9 + grid.io) + grid.h9) + grid.ia) * b.dm;
		var lowPoints = (((grid.h1 + grid.h2) + grid.hP) + grid.hQ) * b.dl;
		var highPoints = (((grid.hp + grid.hq) + grid.hb) + grid.hc) * b.dk;
		var formattingPoints = (((grid.g1 + grid.g2) + grid.gP) + grid.gQ) * b.dj;
		var docPoints = (((((((grid.gQ * b.dj) + (grid.hQ * b.dl)) + (grid.iu * b.dn)) + (grid.ia * b.dm)) + (grid.hc * b.dk)) + (grid.iV * b.$7)) + (grid.gb * b.di)) + (grid.jk * b.dp);
		var copyPoints = (((grid.go + grid.gp) + grid.ga) + grid.gb) * b.di;
		var commentPoints = (((((((grid.gP * b.dj) + (grid.hP * b.dl)) + (grid.it * b.dn)) + (grid.h9 * b.dm)) + (grid.hb * b.dk)) + (grid.iU * b.$7)) + (grid.ga * b.di)) + (grid.jj * b.dp);
		return {fI: ((((((formattingPoints + lowPoints) + mediumLowPoints) + mediumHighPoints) + highPoints) + movePoints) + copyPoints) + newPoints, f1: commentPoints, gn: copyPoints, gz: docPoints, g0: formattingPoints, ho: highPoints, h0: lowPoints, im: mediumHighPoints, iG: mediumLowPoints, i5: movePoints, jw: newPoints, jY: productionPoints, kp: testPoints};
	});
var $author$project$Model$neutralContentGrid = function (b) {
	return {gg: b.gg, gh: b.gh, gi: b.gi, gV: b.gV, gW: b.gW, gX: b.gX, hh: b.hh, hi: b.hi, hj: b.hj, hV: b.hV, hW: b.hW, hX: b.hX, $8: b.$8, ig: b.ig, ih: b.ih, iz: b.iz, iA: b.iA, iB: b.iB, i_: b.i_, i$: b.i$, i0: b.i0, jp: b.jp, jq: b.jq, jr: b.jr};
};
var $author$project$Model$rawScoringGrid = function (b) {
	return {ga: b.ga, gb: b.gb, go: b.go, gp: b.gp, gP: b.gP, gQ: b.gQ, g1: b.g1, g2: b.g2, hb: b.hb, hc: b.hc, hp: b.hp, hq: b.hq, hP: b.hP, hQ: b.hQ, h1: b.h1, h2: b.h2, h9: b.h9, ia: b.ia, $9: b.$9, io: b.io, it: b.it, iu: b.iu, iH: b.iH, iI: b.iI, iU: b.iU, iV: b.iV, i6: b.i6, i7: b.i7, jj: b.jj, jk: b.jk, jx: b.jx, jy: b.jy};
};
var $author$project$Model$rawScoringGridByShape = function (b) {
	return {f6: b.f6, f7: b.f7, f8: b.f8, f9: b.f9, gc: b.gc, gd: b.gd, ge: b.ge, gf: b.gf, gj: b.gj, gk: b.gk, gl: b.gl, gm: b.gm, gL: b.gL, gM: b.gM, gN: b.gN, gO: b.gO, gR: b.gR, gS: b.gS, gT: b.gT, gU: b.gU, gY: b.gY, gZ: b.gZ, g_: b.g_, g$: b.g$, g7: b.g7, g8: b.g8, g9: b.g9, ha: b.ha, hd: b.hd, he: b.he, hf: b.hf, hg: b.hg, hk: b.hk, hl: b.hl, hm: b.hm, hn: b.hn, hL: b.hL, hM: b.hM, hN: b.hN, hO: b.hO, hR: b.hR, hS: b.hS, hT: b.hT, hU: b.hU, hY: b.hY, hZ: b.hZ, h_: b.h_, h$: b.h$, h5: b.h5, h6: b.h6, h7: b.h7, h8: b.h8, ib: b.ib, ic: b.ic, id: b.id, ie: b.ie, ii: b.ii, ij: b.ij, ik: b.ik, il: b.il, ip: b.ip, iq: b.iq, ir: b.ir, is: b.is, iv: b.iv, iw: b.iw, ix: b.ix, iy: b.iy, iC: b.iC, iD: b.iD, iE: b.iE, iF: b.iF, iQ: b.iQ, iR: b.iR, iS: b.iS, iT: b.iT, iW: b.iW, iX: b.iX, iY: b.iY, iZ: b.iZ, i1: b.i1, i2: b.i2, i3: b.i3, i4: b.i4, jf: b.jf, jg: b.jg, jh: b.jh, ji: b.ji, jl: b.jl, jm: b.jm, jn: b.jn, jo: b.jo, js: b.js, jt: b.jt, ju: b.ju, jv: b.jv};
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
				var _v0 = A5($author$project$Score$redistributeContentCell, factors.dX, factors.dY, neutralComment, neutralDoc, neutralCode);
				var comment = _v0.a;
				var doc = _v0.b;
				var code = _v0.c;
				var _v1 = A3($author$project$Score$splitCodeByExistingRatio, baseProduction, baseTest, code);
				var production = _v1.a;
				var test = _v1.b;
				return {ds: comment, ar: doc, jX: production, ko: test};
			});
		var copy_ = A5(bucket, base.go, base.gp, neutral.gh, neutral.gi, neutral.gg);
		var formatting_ = A5(bucket, base.g1, base.g2, neutral.gW, neutral.gX, neutral.gV);
		var high_ = A5(bucket, base.hp, base.hq, neutral.hi, neutral.hj, neutral.hh);
		var low_ = A5(bucket, base.h1, base.h2, neutral.hW, neutral.hX, neutral.hV);
		var mediumHigh_ = A5(bucket, base.$9, base.io, neutral.ig, neutral.ih, neutral.$8);
		var mediumLow_ = A5(bucket, base.iH, base.iI, neutral.iA, neutral.iB, neutral.iz);
		var move_ = A5(bucket, base.i6, base.i7, neutral.i$, neutral.i0, neutral.i_);
		var new_ = A5(bucket, base.jx, base.jy, neutral.jq, neutral.jr, neutral.jp);
		return {ga: copy_.ds, gb: copy_.ar, go: copy_.jX, gp: copy_.ko, gP: formatting_.ds, gQ: formatting_.ar, g1: formatting_.jX, g2: formatting_.ko, hb: high_.ds, hc: high_.ar, hp: high_.jX, hq: high_.ko, hP: low_.ds, hQ: low_.ar, h1: low_.jX, h2: low_.ko, h9: mediumHigh_.ds, ia: mediumHigh_.ar, $9: mediumHigh_.jX, io: mediumHigh_.ko, it: mediumLow_.ds, iu: mediumLow_.ar, iH: mediumLow_.jX, iI: mediumLow_.ko, iU: move_.ds, iV: move_.ar, i6: move_.jX, i7: move_.ko, jj: new_.ds, jk: new_.ar, jx: new_.jX, jy: new_.ko};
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
				fI: p.fI,
				f1: p.f1,
				gn: p.gn,
				gz: p.gz,
				g0: p.g0,
				ho: p.ho,
				h0: p.h0,
				im: p.im,
				iG: p.iG,
				i5: p.i5,
				jw: p.jw,
				jY: p.jY * liveFactorProduction,
				kp: p.kp * liveFactorTest,
				kF: A4($author$project$Score$traceabilityPoints, breakdown.kE, breakdown.kG, liveTraceabilityWeight, liveBuckets.$7)
			});
	});
var $author$project$DashboardMain$applyLiveWeightsToRows = F7(
	function (liveBuckets, liveComplexity, liveContentFactors, liveFactorProduction, liveFactorTest, liveTraceabilityWeight, rows) {
		return A2(
			$elm$core$List$map,
			function (row) {
				var _v0 = row.af.c3;
				if (_v0.$ === 1) {
					return row;
				} else {
					var info = _v0.a;
					var _v1 = info.cb;
					if (_v1.$ === 1) {
						return row;
					} else {
						var b = _v1.a;
						var scan = row.af;
						return _Utils_update(
							row,
							{
								af: _Utils_update(
									scan,
									{
										c3: $elm$core$Maybe$Just(
											_Utils_update(
												info,
												{
													cb: $elm$core$Maybe$Just(
														A7($author$project$Score$applyLiveWeights, liveBuckets, liveComplexity, liveContentFactors, liveFactorProduction, liveFactorTest, liveTraceabilityWeight, b))
												}))
									})
							});
					}
				}
			},
			rows);
	});
var $author$project$WeightsPanel$liveComplexity = function (state) {
	return state.aO;
};
var $author$project$WeightsPanel$liveContentFactors = function (state) {
	return state.aP;
};
var $author$project$DashboardMain$scoredRowsFor = F3(
	function (weights, panel, rows) {
		if (weights.$ === 1) {
			var w = weights.a;
			var effectiveContent = A2($author$project$WeightsPanel$effectiveContentFactors, w.bL, panel);
			return A7(
				$author$project$DashboardMain$applyLiveWeightsToRows,
				A2($author$project$WeightsPanel$effectiveBuckets, w.bK, panel),
				$author$project$WeightsPanel$liveComplexity(panel),
				$author$project$WeightsPanel$liveContentFactors(panel),
				effectiveContent.gG,
				effectiveContent.gH,
				A2($author$project$WeightsPanel$effectiveTraceabilityWeight, w.b4.b5, panel),
				rows);
		} else {
			return rows;
		}
	});
var $author$project$Table$editableColumn = function (opts) {
	return {
		J: opts.J,
		bb: false,
		cK: $elm$core$Maybe$Just(opts.cK),
		U: opts.U,
		V: opts.V
	};
};
var $author$project$Table$linkColumn = function (opts) {
	return {
		J: opts.J,
		bb: false,
		cK: $elm$core$Maybe$Just(
			function (row) {
				var _v0 = opts.hu(row);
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
								opts.V(row))
							]));
				} else {
					return $elm$html$Html$text(
						opts.V(row));
				}
			}),
		U: opts.U,
		V: opts.V
	};
};
var $author$project$Table$numericColumn = function (opts) {
	return {J: opts.J, bb: true, cK: $elm$core$Maybe$Nothing, U: opts.U, V: opts.V};
};
var $author$project$Table$textColumn = function (opts) {
	return {J: opts.J, bb: false, cK: $elm$core$Maybe$Nothing, U: opts.U, V: opts.V};
};
var $author$project$DashboardMain$EditField = F4(
	function (a, b, c, d) {
		return {$: 4, a: a, b: b, c: c, d: d};
	});
var $author$project$DashboardMain$editLabel = F2(
	function (field, row) {
		return field + (' for ' + (row.t.aC + (' #' + $elm$core$String$fromInt(row.t.aB))));
	});
var $elm$html$Html$input = _VirtualDom_node('input');
var $elm$json$Json$Decode$at = F2(
	function (fields, decoder) {
		return A3($elm$core$List$foldr, $elm$json$Json$Decode$field, decoder, fields);
	});
var $elm$html$Html$Events$targetValue = A2(
	$elm$json$Json$Decode$at,
	_List_fromArray(
		['target', 'value']),
	$elm$json$Json$Decode$string);
var $author$project$DashboardMain$onChangeString = function (toMsg) {
	return A2(
		$elm$html$Html$Events$on,
		'change',
		A2($elm$json$Json$Decode$map, toMsg, $elm$html$Html$Events$targetValue));
};
var $elm$html$Html$Attributes$value = $elm$html$Html$Attributes$stringProperty('value');
var $author$project$DashboardMain$viewColorCell = function (row) {
	return A2(
		$elm$html$Html$input,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$type_('color'),
				A2(
				$elm$html$Html$Attributes$attribute,
				'aria-label',
				A2($author$project$DashboardMain$editLabel, 'Status color', row)),
				$elm$html$Html$Attributes$value(
				A2($elm$core$Maybe$withDefault, '#ffffff', row.bc.fb)),
				$author$project$DashboardMain$onChangeString(
				A3($author$project$DashboardMain$EditField, row.t.aC, row.t.aB, 'status_color'))
			]),
		_List_Nil);
};
var $author$project$DashboardMain$viewRemarksCell = function (row) {
	return A2(
		$elm$html$Html$input,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$type_('text'),
				A2(
				$elm$html$Html$Attributes$attribute,
				'aria-label',
				A2($author$project$DashboardMain$editLabel, 'Remarks', row)),
				$elm$html$Html$Attributes$value(
				A2($elm$core$Maybe$withDefault, '', row.bc.eQ)),
				$author$project$DashboardMain$onChangeString(
				A3($author$project$DashboardMain$EditField, row.t.aC, row.t.aB, 'remarks'))
			]),
		_List_Nil);
};
var $author$project$DashboardMain$viewStatusCell = function (row) {
	return A2(
		$elm$html$Html$input,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$type_('text'),
				A2(
				$elm$html$Html$Attributes$attribute,
				'aria-label',
				A2($author$project$DashboardMain$editLabel, 'Status', row)),
				$elm$html$Html$Attributes$value(
				A2($elm$core$Maybe$withDefault, '', row.bc.fc)),
				$author$project$DashboardMain$onChangeString(
				A3($author$project$DashboardMain$EditField, row.t.aC, row.t.aB, 'status_text'))
			]),
		_List_Nil);
};
var $author$project$DashboardMain$breakdownOf = function (row) {
	return A2(
		$elm$core$Maybe$andThen,
		function ($) {
			return $.cb;
		},
		row.af.c3);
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
var $author$project$DashboardMain$weightedPointsText = F2(
	function (accessor, row) {
		var _v0 = $author$project$DashboardMain$breakdownOf(row);
		if (!_v0.$) {
			var b = _v0.a;
			return A2(
				$myrho$elm_round$Round$round,
				2,
				accessor(b));
		} else {
			return 'N/A';
		}
	});
var $author$project$DashboardMain$tableConfig = function (page) {
	return {
		f$: _List_fromArray(
			[
				$author$project$Table$textColumn(
				{
					J: 'Repo',
					U: true,
					V: function (r) {
						return r.t.aC;
					}
				}),
				$author$project$Table$linkColumn(
				{
					hu: function (r) {
						return $elm$core$Maybe$Just(r.t.jT);
					},
					J: 'PR',
					U: false,
					V: function (r) {
						return $elm$core$String$fromInt(r.t.aB);
					}
				}),
				$author$project$Table$textColumn(
				{
					J: 'Title',
					U: false,
					V: function (r) {
						return r.t.fo;
					}
				}),
				$author$project$Table$textColumn(
				{
					J: 'User',
					U: false,
					V: function (r) {
						return r.t.b9;
					}
				}),
				$author$project$Table$textColumn(
				{
					J: 'State',
					U: false,
					V: function (r) {
						return r.cv.eH;
					}
				}),
				$author$project$Table$textColumn(
				{
					J: 'Updated',
					U: false,
					V: function (r) {
						return r.cv.kK;
					}
				}),
				$author$project$Table$numericColumn(
				{
					J: '+Lines',
					U: false,
					V: function (r) {
						return $elm$core$String$fromInt(r.af.cw);
					}
				}),
				$author$project$Table$numericColumn(
				{
					J: '-Lines',
					U: false,
					V: function (r) {
						return $elm$core$String$fromInt(r.af.cx);
					}
				}),
				$author$project$Table$numericColumn(
				{
					J: 'Added Pts',
					U: false,
					V: $author$project$DashboardMain$weightedPointsText(
						function ($) {
							return $.fI;
						})
				}),
				$author$project$Table$numericColumn(
				{
					J: 'Removed Pts',
					U: false,
					V: $author$project$DashboardMain$weightedPointsText(
						function ($) {
							return $.j1;
						})
				}),
				$author$project$Table$editableColumn(
				{
					J: 'Status',
					cK: $author$project$DashboardMain$viewStatusCell,
					U: false,
					V: function (r) {
						return A2($elm$core$Maybe$withDefault, '', r.bc.fc);
					}
				}),
				$author$project$Table$editableColumn(
				{
					J: 'Color',
					cK: $author$project$DashboardMain$viewColorCell,
					U: false,
					V: function (r) {
						return A2($elm$core$Maybe$withDefault, '#ffffff', r.bc.fb);
					}
				}),
				$author$project$Table$editableColumn(
				{
					J: 'Remarks',
					cK: $author$project$DashboardMain$viewRemarksCell,
					U: false,
					V: function (r) {
						return A2($elm$core$Maybe$withDefault, '', r.bc.eQ);
					}
				})
			]),
		g3: $elm$core$Maybe$Nothing,
		hw: function () {
			switch (page) {
				case 0:
					return 'dashboard-board-table';
				case 1:
					return 'dashboard-history-table';
				default:
					return 'dashboard-trends-table';
			}
		}(),
		j8: $elm$core$Basics$always($elm$core$Maybe$Nothing)
	};
};
var $elm$core$List$all = F2(
	function (isOkay, list) {
		return !A2(
			$elm$core$List$any,
			A2($elm$core$Basics$composeL, $elm$core$Basics$not, isOkay),
			list);
	});
var $elm$core$Tuple$pair = F2(
	function (a, b) {
		return _Utils_Tuple2(a, b);
	});
var $author$project$Table$passesFilters = F3(
	function (config, state, row) {
		return A2(
			$elm$core$List$all,
			function (_v0) {
				var i = _v0.a;
				var col = _v0.b;
				var _v1 = A2($elm$core$Dict$get, i, state.ax);
				if (_v1.$ === 1) {
					return true;
				} else {
					var allowed = _v1.a;
					return A2(
						$elm$core$Set$member,
						col.V(row),
						allowed);
				}
			},
			A2($elm$core$List$indexedMap, $elm$core$Tuple$pair, config.f$));
	});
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
				return A2($author$project$Table$nth, c, config.f$);
			},
			state.aW);
		if (_v0.$ === 1) {
			return rows;
		} else {
			var col = _v0.a;
			var cmp = F2(
				function (ra, rb) {
					var order = col.bb ? A2(
						$author$project$Table$compareNumeric,
						col.V(ra),
						col.V(rb)) : A2(
						$author$project$Table$compareText,
						col.V(ra),
						col.V(rb));
					return state.aH ? order : $author$project$Table$flipOrder(order);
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
var $elm$html$Html$Attributes$tabindex = function (n) {
	return A2(
		_VirtualDom_attribute,
		'tabIndex',
		$elm$core$String$fromInt(n));
};
var $elm$html$Html$table = _VirtualDom_node('table');
var $elm$html$Html$tbody = _VirtualDom_node('tbody');
var $elm$html$Html$thead = _VirtualDom_node('thead');
var $author$project$Table$ToggleFilterPanel = F3(
	function (a, b, c) {
		return {$: 1, a: a, b: b, c: c};
	});
var $author$project$Table$filterButtonId = F2(
	function (tableId, col) {
		return tableId + ('-filter-btn-' + $elm$core$String$fromInt(col));
	});
var $elm$html$Html$Attributes$id = $elm$html$Html$Attributes$stringProperty('id');
var $author$project$Table$stickyAttrs = function (col) {
	return col.U ? _List_fromArray(
		[
			$elm$html$Html$Attributes$class('sticky-col')
		]) : _List_Nil;
};
var $elm$virtual_dom$VirtualDom$Custom = function (a) {
	return {$: 3, a: a};
};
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
			{iL: msg, jW: false, kh: true}));
};
var $elm$html$Html$th = _VirtualDom_node('th');
var $elm$html$Html$tr = _VirtualDom_node('tr');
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
				A2($elm$core$List$map, col.V, rows)));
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
								state.aa));
						var domId = A2($author$project$Table$filterButtonId, config.hw, i);
						var active = A2($elm$core$Dict$member, i, state.ax);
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
				config.f$));
	});
var $elm$html$Html$td = _VirtualDom_node('td');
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
				config.f$,
				cells));
	});
var $author$project$Table$SortBy = function (a) {
	return {$: 0, a: a};
};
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
							state.aW,
							$elm$core$Maybe$Just(i))) ? _List_fromArray(
							[
								A2(
								$elm$html$Html$Attributes$attribute,
								'aria-sort',
								state.aH ? 'ascending' : 'descending')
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
									$elm$html$Html$text(col.J)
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
									$elm$html$Html$text(col.J)
								]));
						var arrow = _Utils_eq(
							state.aW,
							$elm$core$Maybe$Just(i)) ? (state.aH ? ' \u25B2' : ' \u25BC') : '';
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
				config.f$));
	});
var $author$project$Table$ApplyFilter = {$: 7};
var $author$project$Table$CancelFilter = {$: 8};
var $author$project$Table$ClearAllVisible = {$: 6};
var $author$project$Table$SelectAllVisible = {$: 5};
var $author$project$Table$SetSearch = function (a) {
	return {$: 3, a: a};
};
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
var $elm$virtual_dom$VirtualDom$style = _VirtualDom_style;
var $elm$html$Html$Attributes$style = $elm$virtual_dom$VirtualDom$style;
var $author$project$Table$ToggleValue = function (a) {
	return {$: 4, a: a};
};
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
							A2($elm$core$Set$member, v, f.S)),
							$elm$html$Html$Events$onClick(
							$author$project$Table$ToggleValue(v))
						]),
					_List_Nil),
					$elm$html$Html$text(
					' ' + ((v === '') ? '(blank)' : v))
				]));
	});
var $author$project$Table$viewOpenPanel = function (state) {
	var _v0 = state.aa;
	if (_v0.$ === 1) {
		return $elm$html$Html$text('');
	} else {
		var f = _v0.a;
		var _v1 = f.cJ;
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
						$elm$core$String$fromFloat(rect.eh) + 'px'),
						A2(
						$elm$html$Html$Attributes$style,
						'top',
						$elm$core$String$fromFloat(rect.fs) + 'px')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$input,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$type_('text'),
								$elm$html$Html$Attributes$placeholder('Search values...'),
								$elm$html$Html$Attributes$value(f.bx),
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
		var _v0 = config.j8(row);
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
								var _v0 = col.cK;
								if (!_v0.$) {
									var render = _v0.a;
									return render(row);
								} else {
									return $elm$html$Html$text(
										col.V(row));
								}
							}()
							]));
				},
				config.f$));
	});
var $author$project$Table$viewWith = F5(
	function (regionLabel, toMsg, config, state, allRows) {
		var visible = A3($author$project$Table$filteredAndSorted, config, state, allRows);
		var modern = !_Utils_eq(regionLabel, $elm$core$Maybe$Nothing);
		var grandTotalRow = function () {
			var _v1 = config.g3;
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
var $author$project$Table$viewModern = function (regionLabel) {
	return $author$project$Table$viewWith(
		$elm$core$Maybe$Just(regionLabel));
};
var $author$project$DashboardMain$WeightsPanelMsg = function (a) {
	return {$: 12, a: a};
};
var $elm$html$Html$details = _VirtualDom_node('details');
var $elm$html$Html$summary = _VirtualDom_node('summary');
var $author$project$WeightsPanel$Reset = {$: 6};
var $author$project$WeightsPanel$SetCopyMatchThreshold = function (a) {
	return {$: 5, a: a};
};
var $author$project$WeightsPanel$SetMoveMatchThreshold = function (a) {
	return {$: 4, a: a};
};
var $elm$html$Html$h3 = _VirtualDom_node('h3');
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
	return ((factors.gG !== 1.0) || (factors.gH !== 1.0)) ? _List_fromArray(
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
					current.dj,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{dj: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Low',
					current.dl,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{dl: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Medium-Low',
					current.dn,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{dn: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Medium-High',
					current.dm,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{dm: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'High',
					current.dk,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{dk: v});
						})),
					A4(
					$author$project$WeightsPanel$sliderRow,
					current,
					'Move',
					current.$7,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{$7: v});
						}))
				]),
			_Utils_ap(
				showCopy ? _List_fromArray(
					[
						A4(
						$author$project$WeightsPanel$sliderRow,
						current,
						'Copy',
						current.di,
						F2(
							function (c, v) {
								return _Utils_update(
									c,
									{di: v});
							}))
					]) : _List_Nil,
				_List_fromArray(
					[
						A4(
						$author$project$WeightsPanel$sliderRow,
						current,
						'New',
						current.dp,
						F2(
							function (c, v) {
								return _Utils_update(
									c,
									{dp: v});
							}))
					])));
		var contentRows = _Utils_ap(
			_List_fromArray(
				[
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Production',
					currentContentFactors.gG,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gG: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Test',
					currentContentFactors.gH,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{gH: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Comment',
					currentContentFactors.dX,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{dX: v});
						})),
					A4(
					$author$project$WeightsPanel$contentSliderRow,
					currentContentFactors,
					'Doc',
					currentContentFactors.dY,
					F2(
						function (c, v) {
							return _Utils_update(
								c,
								{dY: v});
						}))
				]),
			$author$project$WeightsPanel$contentFactorWarning(currentContentFactors));
		var complexityRows = _List_fromArray(
			[
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Plain',
				currentComplexity.dw,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{dw: v});
					})),
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Branching',
				currentComplexity.dt,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{dt: v});
					})),
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Nested',
				currentComplexity.dv,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{dv: v});
					})),
				A4(
				$author$project$WeightsPanel$complexitySliderRow,
				currentComplexity,
				'Cap',
				currentComplexity.du,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{du: v});
					}))
			]);
		var classificationRows = _List_fromArray(
			[
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Low / Medium-Low cutoff',
				current.fk,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fk: v});
					})),
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Medium-Low / Medium-High cutoff',
				current.fm,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fm: v});
					})),
				A5(
				$author$project$WeightsPanel$thresholdSliderRow,
				canRescan,
				current,
				'Medium-High / High cutoff',
				current.fl,
				F2(
					function (c, v) {
						return _Utils_update(
							c,
							{fl: v});
					})),
				A4($author$project$WeightsPanel$matchThresholdSliderRow, canRescan, 'Move match threshold', currentMoveMatchThreshold, $author$project$WeightsPanel$SetMoveMatchThreshold),
				A4($author$project$WeightsPanel$matchThresholdSliderRow, canRescan, 'Copy match threshold', currentCopyMatchThreshold, $author$project$WeightsPanel$SetCopyMatchThreshold)
			]);
		var adjusted = (!_Utils_eq(state.a7, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.ba, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.aO, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.aP, $elm$core$Maybe$Nothing)) || ((!_Utils_eq(state.a9, $elm$core$Maybe$Nothing)) || (!_Utils_eq(state.a8, $elm$core$Maybe$Nothing))))));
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
var $author$project$DashboardMain$ClickedApplyWeights = {$: 13};
var $author$project$DashboardMain$viewApplyWeightsControls = F2(
	function (model, rowCount) {
		var statusText = function () {
			var _v1 = model.aS;
			switch (_v1.$) {
				case 0:
					return '';
				case 1:
					var progress = _v1.a;
					return 'Rescanning... ' + ($elm$core$String$fromInt(progress.cc) + (' / ' + $elm$core$String$fromInt(progress.b3)));
				default:
					var done = _v1.a;
					return (!done.aw) ? ('Rescanned ' + ($elm$core$String$fromInt(done.b3) + ' PR(s) under the new weights.')) : ('Rescanned ' + ($elm$core$String$fromInt(done.b3 - done.aw) + (' / ' + ($elm$core$String$fromInt(done.b3) + (' PR(s); ' + ($elm$core$String$fromInt(done.aw) + ' failed -- see the browser console/network tab for details.'))))));
			}
		}();
		var running = function () {
			var _v0 = model.aS;
			if (_v0.$ === 1) {
				return true;
			} else {
				return false;
			}
		}();
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('dashboard-actions')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$type_('button'),
							$elm$html$Html$Attributes$class('btn'),
							$elm$html$Html$Attributes$disabled(running),
							$elm$html$Html$Events$onClick($author$project$DashboardMain$ClickedApplyWeights)
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							'Apply (rescan ' + ($elm$core$String$fromInt(rowCount) + ' PR(s))'))
						])),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							A2($elm$html$Html$Attributes$attribute, 'role', 'status')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(statusText)
						]))
				]));
	});
var $author$project$DashboardMain$CancelSaveWeights = {$: 17};
var $author$project$DashboardMain$ClickedSaveWeights = {$: 15};
var $author$project$DashboardMain$ConfirmSaveWeights = {$: 16};
var $author$project$DashboardMain$viewSaveWeightsControls = function (model) {
	var saving = _Utils_eq(model.aV, $author$project$DashboardMain$SaveSaving);
	var resultText = function () {
		var _v0 = model.aV;
		switch (_v0.$) {
			case 0:
				return $elm$html$Html$text('');
			case 1:
				return $elm$html$Html$text(' Saving...');
			case 2:
				var saved = _v0.a;
				return $elm$html$Html$text('Saved as server defaults (by ' + (saved.b8 + (' at ' + (saved.b7 + ').'))));
			default:
				var e = _v0.a;
				return $elm$html$Html$text(' Failed to save: ' + e);
		}
	}();
	return model.aU ? A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('callout warn')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$p,
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text('This changes the defaults for future scans and reports that use this server\'s config file, not just the PRs on this page. Continue?')
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('dashboard-actions')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$type_('button'),
								$elm$html$Html$Attributes$class('btn primary'),
								$elm$html$Html$Events$onClick($author$project$DashboardMain$ConfirmSaveWeights)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Yes, save server defaults')
							])),
						A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$type_('button'),
								$elm$html$Html$Attributes$class('btn'),
								$elm$html$Html$Events$onClick($author$project$DashboardMain$CancelSaveWeights)
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Cancel')
							]))
					]))
			])) : A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('dashboard-actions')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$button,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$type_('button'),
						$elm$html$Html$Attributes$class('btn'),
						$elm$html$Html$Attributes$disabled(saving),
						$elm$html$Html$Events$onClick($author$project$DashboardMain$ClickedSaveWeights)
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Save as server defaults')
					])),
				A2(
				$elm$html$Html$span,
				_List_fromArray(
					[
						A2($elm$html$Html$Attributes$attribute, 'role', 'status')
					]),
				_List_fromArray(
					[resultText]))
			]));
};
var $author$project$DashboardMain$viewWeightsPanel = F2(
	function (model, rows) {
		var _v0 = model.aE;
		if (_v0.$ === 1) {
			var w = _v0.a;
			var showCopy = A2(
				$elm$core$List$any,
				function (r) {
					return A2(
						$elm$core$Maybe$withDefault,
						false,
						A2(
							$elm$core$Maybe$map,
							function (b) {
								return b.f5 > 0;
							},
							$author$project$DashboardMain$breakdownOf(r)));
				},
				rows);
			return A2(
				$elm$html$Html$details,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('card dashboard-weights no-print')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$summary,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text('Scoring weights')
							])),
						A2(
						$elm$html$Html$map,
						$author$project$DashboardMain$WeightsPanelMsg,
						A9($author$project$WeightsPanel$view, w.bK, w.cd, w.bL, w.b4.b5, w.cC.cD, w.ce.cf, showCopy, true, model.aF)),
						A2(
						$author$project$DashboardMain$viewApplyWeightsControls,
						model,
						$elm$core$List$length(rows)),
						$author$project$DashboardMain$viewSaveWeightsControls(model)
					]));
		} else {
			return $elm$html$Html$text('');
		}
	});
var $author$project$DashboardMain$viewRows = function (model) {
	var _v0 = model.R;
	switch (_v0.$) {
		case 0:
			return $author$project$DashboardMain$messageCard('Loading pull requests…');
		case 2:
			var e = _v0.a;
			return A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('callout warn'),
						A2($elm$html$Html$Attributes$attribute, 'role', 'alert')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						'Failed to load PRs: ' + $author$project$DashboardMain$httpErrorToString(e))
					]));
		default:
			var rows = _v0.a;
			return A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('grid dashboard-rows')
					]),
				_List_fromArray(
					[
						A2($author$project$DashboardMain$viewWeightsPanel, model, rows),
						$elm$core$List$isEmpty(rows) ? $author$project$DashboardMain$messageCard(
						(!model.Q) ? 'No open pull requests to show.' : 'No pull requests to show for this history filter.') : A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('card flush dashboard-table')
							]),
						_List_fromArray(
							[
								A5(
								$author$project$Table$viewModern,
								'Pull requests',
								$author$project$DashboardMain$TableMsg,
								$author$project$DashboardMain$tableConfig(model.Q),
								model.bz,
								A3($author$project$DashboardMain$scoredRowsFor, model.aE, model.aF, rows))
							]))
					]));
	}
};
var $elm$html$Html$section = _VirtualDom_node('section');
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
var $author$project$Modern$Ui$grid = $elm$html$Html$div(
	_List_fromArray(
		[
			$elm$html$Html$Attributes$class('grid bento')
		]));
var $author$project$DashboardMain$viewBucketFilter = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('dashboard-actions no-print')
			]),
		_List_fromArray(
			[
				A3(
				$author$project$DashboardMain$filterLinks,
				'LOC velocity time bucket',
				model.I,
				_List_fromArray(
					[
						_Utils_Tuple3('Month', '/trends?bucket=month', 'month'),
						_Utils_Tuple3('Week', '/trends?bucket=week', 'week')
					])),
				A2(
				$elm$html$Html$a,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('btn'),
						$elm$html$Html$Attributes$href('/api/trends/loc.xlsx?bucket=' + model.I)
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Download as XLSX')
					]))
			]));
};
var $author$project$DashboardMain$dedupConsecutive = function (values) {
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
var $author$project$DashboardMain$locTrendBuckets = function (rows) {
	return $author$project$DashboardMain$dedupConsecutive(
		A2(
			$elm$core$List$map,
			function ($) {
				return $.I;
			},
			rows));
};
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
var $author$project$DashboardMain$locTrendCells = function (rows) {
	return $elm$core$Dict$fromList(
		A2(
			$elm$core$List$map,
			function (r) {
				return _Utils_Tuple2(
					_Utils_Tuple2(r.I, r.b9),
					_Utils_Tuple2(r.cw, r.cx));
			},
			rows));
};
var $author$project$DashboardMain$takeWhile = F2(
	function (pred, list) {
		if (!list.b) {
			return _List_Nil;
		} else {
			var x = list.a;
			var rest = list.b;
			return pred(x) ? A2(
				$elm$core$List$cons,
				x,
				A2($author$project$DashboardMain$takeWhile, pred, rest)) : _List_Nil;
		}
	});
var $author$project$DashboardMain$locTrendUsers = function (rows) {
	if (!rows.b) {
		return _List_Nil;
	} else {
		var first = rows.a;
		return A2(
			$elm$core$List$map,
			function ($) {
				return $.b9;
			},
			A2(
				$author$project$DashboardMain$takeWhile,
				function (r) {
					return _Utils_eq(r.I, first.I);
				},
				rows));
	}
};
var $elm$html$Html$Attributes$scope = $elm$html$Html$Attributes$stringProperty('scope');
var $author$project$DashboardMain$viewLocTrendTable = function (rows) {
	if ($elm$core$List$isEmpty(rows)) {
		return A2(
			$elm$html$Html$p,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('empty')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text('No dated, merged PRs yet. Run a scan from the Board, then reload this page.')
				]));
	} else {
		var users = $author$project$DashboardMain$locTrendUsers(rows);
		var cells = $author$project$DashboardMain$locTrendCells(rows);
		var cell = F2(
			function (bucket, user) {
				var _v0 = A2(
					$elm$core$Maybe$withDefault,
					_Utils_Tuple2(0, 0),
					A2(
						$elm$core$Dict$get,
						_Utils_Tuple2(bucket, user),
						cells));
				var added = _v0.a;
				var removed = _v0.b;
				return A2(
					$elm$html$Html$td,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('num')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('plus')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(
									'+' + $author$project$Modern$Format$int(added))
								])),
							$elm$html$Html$text(' / '),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('minus')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(
									'−' + $author$project$Modern$Format$int(removed))
								]))
						]));
			});
		var buckets = $author$project$DashboardMain$locTrendBuckets(rows);
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('table-wrap'),
					$elm$html$Html$Attributes$tabindex(0),
					A2($elm$html$Html$Attributes$attribute, 'role', 'region'),
					A2($elm$html$Html$Attributes$attribute, 'aria-label', 'LOC velocity by user')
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
										$elm$core$List$cons,
										A2(
											$elm$html$Html$th,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('first'),
													$elm$html$Html$Attributes$scope('col')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('User')
												])),
										A2(
											$elm$core$List$map,
											function (b) {
												return A2(
													$elm$html$Html$th,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('num'),
															$elm$html$Html$Attributes$scope('col')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text(b)
														]));
											},
											buckets)))
								])),
							A2(
							$elm$html$Html$tbody,
							_List_Nil,
							A2(
								$elm$core$List$map,
								function (user) {
									return A2(
										$elm$html$Html$tr,
										_List_Nil,
										A2(
											$elm$core$List$cons,
											A2(
												$elm$html$Html$th,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('first'),
														$elm$html$Html$Attributes$scope('row')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(user)
													])),
											A2(
												$elm$core$List$map,
												function (b) {
													return A2(cell, b, user);
												},
												buckets)));
								},
								users))
						]))
				]));
	}
};
var $author$project$DashboardMain$viewLocTrendSection = function (model) {
	var _v0 = model.bs;
	switch (_v0.$) {
		case 0:
			return A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('muted'),
						A2($elm$html$Html$Attributes$attribute, 'role', 'status')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Loading LOC velocity…')
					]));
		case 2:
			var e = _v0.a;
			return A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('callout warn'),
						A2($elm$html$Html$Attributes$attribute, 'role', 'alert')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						'Failed to load LOC trends: ' + $author$project$DashboardMain$httpErrorToString(e))
					]));
		default:
			var rows = _v0.a;
			return $author$project$DashboardMain$viewLocTrendTable(rows);
	}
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
var $author$project$Modern$Chart$percent = F2(
	function (value, total) {
		return $elm$core$String$fromFloat(
			(100 * value) / A2($elm$core$Basics$max, 1, total)) + '%';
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
var $author$project$Modern$Chart$monthlySummary = F2(
	function (months, series) {
		return A3($author$project$Modern$Chart$monthlyWith, months, series, $elm$core$Maybe$Nothing);
	});
var $author$project$DashboardMain$viewMonthlyTrendChart = function (model) {
	var _v0 = model.bt;
	switch (_v0.$) {
		case 0:
			return A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('muted'),
						A2($elm$html$Html$Attributes$attribute, 'role', 'status')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Loading monthly trends…')
					]));
		case 2:
			var e = _v0.a;
			return A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('callout warn'),
						A2($elm$html$Html$Attributes$attribute, 'role', 'alert')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						'Failed to load monthly trends: ' + $author$project$DashboardMain$httpErrorToString(e))
					]));
		default:
			if (!_v0.a.b) {
				return A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('empty')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('No dated PR data yet. Run a scan from the Board, then reload this page.')
						]));
			} else {
				var infos = _v0.a;
				return A2(
					$author$project$Modern$Chart$monthlySummary,
					A2(
						$elm$core$List$map,
						function ($) {
							return $.iP;
						},
						infos),
					_List_fromArray(
						[
							_Utils_Tuple3(
							'Opened',
							'var(--opened)',
							A2(
								$elm$core$List$map,
								function ($) {
									return $.jJ;
								},
								infos)),
							_Utils_Tuple3(
							'Merged',
							'var(--merged)',
							A2(
								$elm$core$List$map,
								function ($) {
									return $.iK;
								},
								infos))
						]));
			}
	}
};
var $author$project$DashboardMain$viewTrends = function (model) {
	return $author$project$Modern$Ui$grid(
		_List_fromArray(
			[
				A4(
				$author$project$Modern$Ui$card,
				12,
				'Opened vs. merged PRs by month',
				'Opened by creation month; merged by completion month.',
				_List_fromArray(
					[
						$author$project$DashboardMain$viewMonthlyTrendChart(model)
					])),
				A4(
				$author$project$Modern$Ui$card,
				12,
				'LOC velocity by user',
				'Added and removed lines from merged pull requests.',
				_List_fromArray(
					[
						$author$project$DashboardMain$viewBucketFilter(model),
						$author$project$DashboardMain$viewLocTrendSection(model)
					]))
			]));
};
var $author$project$DashboardMain$viewVersionBanner = function (model) {
	return model.b0 ? A2(
		$elm$html$Html$p,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('callout warn'),
				A2($elm$html$Html$Attributes$attribute, 'role', 'status')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text('A new dashboard version is available. '),
				A2(
				$elm$html$Html$a,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$href('')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Reload this page')
					])),
				$elm$html$Html$text(' to use it.')
			])) : $elm$html$Html$text('');
};
var $author$project$DashboardMain$view = function (model) {
	var heading = function () {
		var _v1 = model.Q;
		switch (_v1) {
			case 0:
				return A2($author$project$Modern$Ui$heading, 'Open pull requests', 'Track work in progress and update PR status, color, or remarks.');
			case 1:
				return A2($author$project$Modern$Ui$heading, 'Pull request history', 'Browse merged or closed pull requests and update their notes.');
			default:
				return A2($author$project$Modern$Ui$heading, 'Trends', 'Follow pull request activity and delivered lines over time.');
		}
	}();
	var body = function () {
		var _v0 = model.Q;
		switch (_v0) {
			case 0:
				return _List_fromArray(
					[
						$author$project$DashboardMain$viewPatchError(model),
						$author$project$DashboardMain$viewRows(model)
					]);
			case 1:
				return _List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dashboard-actions no-print')
							]),
						_List_fromArray(
							[
								$author$project$DashboardMain$viewHistoryFilter(model)
							])),
						$author$project$DashboardMain$viewPatchError(model),
						$author$project$DashboardMain$viewRows(model)
					]);
			default:
				return _List_fromArray(
					[
						$author$project$DashboardMain$viewTrends(model)
					]);
		}
	}();
	return A2(
		$author$project$Modern$Shell$root,
		model.aY,
		_List_fromArray(
			[
				A3(
				$author$project$Modern$Shell$view,
				{
					f_: model.by,
					g5: $author$project$DashboardMain$navGroups(model.Q),
					jc: 'Dashboard pages',
					kj: model.a1,
					aY: model.aY,
					fo: 'LOC Dashboard',
					kz: $author$project$DashboardMain$ToggleSidebar,
					kA: $author$project$DashboardMain$ToggleTheme
				},
				_List_Nil,
				{
					fG: _List_Nil,
					dg: A2(
						$elm$html$Html$main_,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('main')
							]),
						A2(
							$elm$core$List$cons,
							$author$project$DashboardMain$viewVersionBanner(model),
							A2(
								$elm$core$List$cons,
								heading,
								A2(
									$elm$core$List$cons,
									A2(
										$elm$html$Html$map,
										$author$project$DashboardMain$ScanMsg,
										A2($author$project$Dashboard$Scan$view, !model.Q, model.af)),
									body)))),
					f4: $elm$html$Html$text('')
				})
			]));
};
var $author$project$DashboardMain$main = $elm$browser$Browser$element(
	{hA: $author$project$DashboardMain$init, ki: $author$project$DashboardMain$subscriptions, kJ: $author$project$DashboardMain$update, kM: $author$project$DashboardMain$view});
_Platform_export({'DashboardMain':{'init':$author$project$DashboardMain$main(
	A2(
		$elm$json$Json$Decode$andThen,
		function (workspace) {
			return A2(
				$elm$json$Json$Decode$andThen,
				function (version) {
					return A2(
						$elm$json$Json$Decode$andThen,
						function (systemDark) {
							return A2(
								$elm$json$Json$Decode$andThen,
								function (stateFilter) {
									return A2(
										$elm$json$Json$Decode$andThen,
										function (savedTheme) {
											return A2(
												$elm$json$Json$Decode$andThen,
												function (page) {
													return A2(
														$elm$json$Json$Decode$andThen,
														function (bucket) {
															return $elm$json$Json$Decode$succeed(
																{I: bucket, Q: page, cM: savedTheme, au: stateFilter, cX: systemDark, c0: version, a1: workspace});
														},
														A2($elm$json$Json$Decode$field, 'bucket', $elm$json$Json$Decode$string));
												},
												A2($elm$json$Json$Decode$field, 'page', $elm$json$Json$Decode$string));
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
									'stateFilter',
									$elm$json$Json$Decode$oneOf(
										_List_fromArray(
											[
												$elm$json$Json$Decode$null($elm$core$Maybe$Nothing),
												A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, $elm$json$Json$Decode$string)
											]))));
						},
						A2($elm$json$Json$Decode$field, 'systemDark', $elm$json$Json$Decode$bool));
				},
				A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string));
		},
		A2($elm$json$Json$Decode$field, 'workspace', $elm$json$Json$Decode$string)))(0)}});}(this));