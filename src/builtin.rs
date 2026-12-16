use crate::core;
use crate::types;

macro_rules! defun {
    ($name: ident, $arg: ident, $env: ident, _, $body: block) => {
        pub fn $name(
            $arg: &types::RuspExp,
            $env: &mut types::RuspEnv,
        ) -> anyhow::Result<types::RuspExp> {
            types::extract_args!($arg, $env, _, $body)
        }
    };
    ($name: ident, $arg: ident, $env: ident, $arglist: tt, $body: block) => {
        pub fn $name(
            $arg: &types::RuspExp,
            $env: &mut types::RuspEnv,
        ) -> anyhow::Result<types::RuspExp> {
            types::extract_args!($arg, $env, $arglist, $body)
        }
    };
}

macro_rules! basic_op {
    ($arg: ident, $env: ident, $int_op: expr, $float_op: expr, $init: expr, $first_init_p: expr) => {{
        use types::RuspAtom::{Float, Int};
        use types::RuspExp::Atom;

        let arg_lst = $arg.into_iter().collect::<Result<Vec<_>, _>>()?;
        let lst = arg_lst
            .iter()
            .map(|x| core::eval(x, $env))
            .collect::<Result<Vec<_>, _>>()?;

        anyhow::ensure!(
            lst.iter().all(|x| x.numberp()),
            types::RuspErr::WrongTypeArgument {
                expected: "list<number>".into(),
                actual: format!(
                    "({})",
                    lst.iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                )
                .into()
            }
        );

        if lst.is_empty() {
            return Ok(Atom(Int($init)));
        }

        let floatp = lst.iter().any(types::RuspExp::floatp);
        let mut iter = lst.into_iter();
        if floatp {
            let to_float = |x| match x {
                Atom(Int(i)) => i as f64,
                Atom(Float(f)) => f,
                _ => unreachable!("operand types checked above"),
            };
            let init = if $first_init_p {
                to_float(iter.next().unwrap())
            } else {
                $init as f64
            };
            return Ok(Atom(Float(iter.map(to_float).fold(init, $float_op))));
        }

        let to_int = |x| match x {
            Atom(Int(i)) => i,
            _ => unreachable!("operand types checked above"),
        };
        let init: i64 = if $first_init_p {
            to_int(iter.next().unwrap())
        } else {
            $init
        };
        let value = iter.map(to_int).try_fold(init, $int_op)?;
        Ok(Atom(Int(value)))
    }};
}

macro_rules! basic_pred {
    ($arg: ident, $env: ident, $fn: expr) => {{
        let arg_lst = $arg.into_iter().collect::<Result<Vec<_>, _>>()?;

        let lst = arg_lst
            .iter()
            .map(|x| core::eval(x, $env))
            .collect::<Result<Vec<_>, _>>()?;

        anyhow::ensure!(
            lst.iter().all(|x| x.numberp()),
            types::RuspErr::WrongTypeArgument {
                expected: "list<number>".into(),
                actual: format!(
                    "({})",
                    lst.iter()
                        .map(|e| e.to_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                )
                .into()
            }
        );

        if lst.len() <= 1 {
            return Ok(types::t!());
        }

        let floatp = lst.iter().any(|x| x.floatp());
        let mut iter = lst.into_iter();
        let mut res: bool = true;

        if floatp {
            let mut last_value: f64 = match iter.next().unwrap() {
                types::RuspExp::Atom(types::RuspAtom::Int(i)) => i as f64,
                types::RuspExp::Atom(types::RuspAtom::Float(f)) => f,
                _ => unreachable!(),
            };
            for x in iter {
                match x {
                    types::RuspExp::Atom(types::RuspAtom::Int(i)) => {
                        if !$fn(last_value, i as f64) {
                            res = false;
                            break;
                        }
                        last_value = i as f64;
                    }
                    types::RuspExp::Atom(types::RuspAtom::Float(f)) => {
                        if !$fn(last_value, f) {
                            res = false;
                            break;
                        }
                        last_value = f;
                    }
                    _ => unreachable!(),
                }
            }
            if res {
                return Ok(types::t!());
            }
            return Ok(types::nil!());
        }

        let mut last_value: i64 = match iter.next().unwrap() {
            types::RuspExp::Atom(types::RuspAtom::Int(i)) => i,
            _ => unreachable!(),
        };
        for x in iter {
            match x {
                types::RuspExp::Atom(types::RuspAtom::Int(i)) => {
                    if !$fn(last_value, i) {
                        res = false;
                        break;
                    }
                    last_value = i;
                }
                _ => unreachable!(),
            }
        }
        if res {
            return Ok(types::t!());
        }
        Ok(types::nil!())
    }};
}

fn checked_integer(value: Option<i64>) -> anyhow::Result<i64> {
    value.ok_or_else(|| anyhow::anyhow!("Integer arithmetic overflow"))
}

defun!(arith_plus, arg, env, _, {
    basic_op!(
        arg,
        env,
        |acc: i64, x| checked_integer(acc.checked_add(x)),
        |acc, x| acc + x,
        0,
        false
    )
});

defun!(arith_minus, arg, env, _, {
    basic_op!(
        arg,
        env,
        |acc: i64, x| checked_integer(acc.checked_sub(x)),
        |acc, x| acc - x,
        0,
        true
    )
});

defun!(arith_multiply, arg, env, _, {
    basic_op!(
        arg,
        env,
        |acc: i64, x| checked_integer(acc.checked_mul(x)),
        |acc, x| acc * x,
        1,
        false
    )
});

defun!(arith_divide, arg, env, _, {
    basic_op!(
        arg,
        env,
        |acc: i64, x| {
            anyhow::ensure!(x != 0, "Integer division by zero");
            checked_integer(acc.checked_div(x))
        },
        |acc, x| acc / x,
        1,
        true
    )
});

defun!(arith_eq, arg, env, _, {
    basic_pred!(arg, env, |acc, x| acc == x)
});

defun!(arith_neq, arg, env, _, {
    basic_pred!(arg, env, |acc, x| acc != x)
});

defun!(arith_lt, arg, env, _, {
    basic_pred!(arg, env, |acc, x| acc < x)
});

defun!(arith_lte, arg, env, _, {
    basic_pred!(arg, env, |acc, x| acc <= x)
});

defun!(arith_gt, arg, env, _, {
    basic_pred!(arg, env, |acc, x| acc > x)
});

defun!(arith_gte, arg, env, _, {
    basic_pred!(arg, env, |acc, x| acc >= x)
});

defun!(if_, arg, env, (cond, then, &optional else_), {
    if core::eval(cond, env)?.non_nil_p() {
        return core::eval(then, env)
    }
    core::eval(else_, env)
});

defun!(set, arg, env, (sym_, val), {
    let sym = core::eval(sym_, env)?;
    match sym {
        types::RuspExp::Atom(types::RuspAtom::Symbol(s)) => {
            let val = core::eval(val, env)?;
            env.variable.insert(s, val.clone());
            Ok(val)
        }
        _ => Err(anyhow::anyhow!(types::RuspErr::WrongTypeArgument {
            expected: "symbol".into(),
            actual: sym.to_string().into()
        })),
    }
});

defun!(setq, arg, env, (sym, val), {
    match &**sym {
        types::RuspExp::Atom(types::RuspAtom::Symbol(s)) => {
            let val = core::eval(val, env)?;
            env.variable.insert(s.to_string(), val.clone());
            Ok(val)
        }
        _ => Err(anyhow::anyhow!(types::RuspErr::WrongTypeArgument {
            expected: "symbol".into(),
            actual: sym.to_string().into()
        })),
    }
});

defun!(quote, arg, _env, (exp), { Ok(*exp.clone()) });

defun!(lambda, arg, _env, (params, body), {
    Ok(types::RuspExp::Atom(types::RuspAtom::Lambda {
        params: params.clone(),
        body: body.clone(),
    }))
});

defun!(apply, arg, env, (func_, args_), {
    let func = core::eval(func_, env)?;
    let args = core::eval(args_, env)?;

    core::eval_lambda(&func, &args, env)
});
