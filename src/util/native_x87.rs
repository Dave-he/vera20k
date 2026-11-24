/
/
!
 
D
e
t
e
r
m
i
n
i
s
t
i
c
 
i
n
t
e
g
e
r
 
i
m
p
l
e
m
e
n
t
a
t
i
o
n
 
o
f
 
t
h
e
 
f
i
n
i
t
e
 
x
8
7
 
s
u
b
s
e
t
 
u
s
e
d
 
b
y
 
g
a
m
e
m
d
.
/
/
!
/
/
!
 
T
h
e
 
a
c
t
i
v
e
 
p
r
o
c
e
s
s
 
u
s
e
s
 
5
3
-
b
i
t
 
p
r
e
c
i
s
i
o
n
 
a
n
d
 
t
r
u
n
c
a
t
e
-
t
o
w
a
r
d
-
z
e
r
o
 
r
o
u
n
d
i
n
g
.
/
/
!
 
C
a
l
l
e
r
s
 
n
a
m
e
 
e
v
e
r
y
 
o
p
e
r
a
t
i
o
n
 
a
n
d
 
m
e
m
o
r
y
 
s
t
o
r
e
 
s
o
 
e
v
a
l
u
a
t
i
o
n
 
o
r
d
e
r
 
s
t
a
y
s
 
v
i
s
i
b
l
e
.
u
s
e
 
s
t
d
:
:
c
m
p
:
:
O
r
d
e
r
i
n
g
;
u
s
e
 
s
e
r
d
e
:
:
{
D
e
s
e
r
i
a
l
i
z
e
,
 
S
e
r
i
a
l
i
z
e
}
;
u
s
e
 
t
h
i
s
e
r
r
o
r
:
:
E
r
r
o
r
;
m
o
d
 
m
a
s
k
e
d
;
p
u
b
 
u
s
e
 
m
a
s
k
e
d
:
:
{
M
a
s
k
e
d
X
8
7
C
h
o
p
5
3
,
 
M
a
s
k
e
d
X
8
7
O
r
d
e
r
i
n
g
,
 
M
a
s
k
e
d
X
8
7
V
a
l
u
e
}
;
c
o
n
s
t
 
S
I
G
N
I
F
I
C
A
N
D
_
T
O
P
:
 
u
6
4
 
=
 
1
_
u
6
4
 
<
<
 
5
2
;
c
o
n
s
t
 
E
X
T
E
N
D
E
D
_
T
O
P
:
 
u
6
4
 
=
 
1
_
u
6
4
 
<
<
 
5
5
;
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
,
 
H
a
s
h
,
 
S
e
r
i
a
l
i
z
e
,
 
D
e
s
e
r
i
a
l
i
z
e
)
]
p
u
b
 
s
t
r
u
c
t
 
N
a
t
i
v
e
F
3
2
B
i
t
s
(
u
3
2
)
;
i
m
p
l
 
N
a
t
i
v
e
F
3
2
B
i
t
s
 
{
 
 
 
 
p
u
b
 
c
o
n
s
t
 
P
O
S
I
T
I
V
E
_
Z
E
R
O
:
 
S
e
l
f
 
=
 
S
e
l
f
(
0
x
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
#
[
c
f
g
(
t
e
s
t
)
]
 
 
 
 
p
u
b
 
c
o
n
s
t
 
N
E
G
A
T
I
V
E
_
Z
E
R
O
:
 
S
e
l
f
 
=
 
S
e
l
f
(
0
x
8
0
0
0
_
0
0
0
0
)
;
 
 
 
 
p
u
b
 
c
o
n
s
t
 
O
N
E
:
 
S
e
l
f
 
=
 
S
e
l
f
(
0
x
3
f
8
0
_
0
0
0
0
)
;
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
f
r
o
m
_
b
i
t
s
(
b
i
t
s
:
 
u
3
2
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
(
b
i
t
s
)
 
 
 
 
}
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
b
i
t
s
(
s
e
l
f
)
 
-
>
 
u
3
2
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
0
 
 
 
 
}
 
 
 
 
/
/
/
 
I
E
E
E
 
b
i
n
a
r
y
3
2
 
z
e
r
o
,
 
i
n
d
e
p
e
n
d
e
n
t
 
o
f
 
i
t
s
 
s
i
g
n
 
b
i
t
.
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
i
s
_
z
e
r
o
(
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
0
 
&
 
0
x
7
f
f
f
_
f
f
f
f
 
=
=
 
0
 
 
 
 
}
}
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
,
 
H
a
s
h
,
 
S
e
r
i
a
l
i
z
e
,
 
D
e
s
e
r
i
a
l
i
z
e
)
]
p
u
b
 
s
t
r
u
c
t
 
N
a
t
i
v
e
F
6
4
B
i
t
s
(
u
6
4
)
;
i
m
p
l
 
N
a
t
i
v
e
F
6
4
B
i
t
s
 
{
 
 
 
 
p
u
b
 
c
o
n
s
t
 
P
O
S
I
T
I
V
E
_
Z
E
R
O
:
 
S
e
l
f
 
=
 
S
e
l
f
(
0
x
0
0
0
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
#
[
c
f
g
(
t
e
s
t
)
]
 
 
 
 
p
u
b
 
c
o
n
s
t
 
N
E
G
A
T
I
V
E
_
Z
E
R
O
:
 
S
e
l
f
 
=
 
S
e
l
f
(
0
x
8
0
0
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
p
u
b
 
c
o
n
s
t
 
H
A
L
F
:
 
S
e
l
f
 
=
 
S
e
l
f
(
0
x
3
f
e
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
p
u
b
 
c
o
n
s
t
 
O
N
E
:
 
S
e
l
f
 
=
 
S
e
l
f
(
0
x
3
f
f
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
f
r
o
m
_
b
i
t
s
(
b
i
t
s
:
 
u
6
4
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
(
b
i
t
s
)
 
 
 
 
}
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
b
i
t
s
(
s
e
l
f
)
 
-
>
 
u
6
4
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
0
 
 
 
 
}
}
c
o
n
s
t
 
A
D
J
U
S
T
_
F
O
R
_
Z
_
T
H
R
E
S
H
O
L
D
_
L
E
P
T
O
N
S
:
 
i
3
2
 
=
 
7
2
8
;
/
/
/
 
S
t
a
n
d
a
r
d
-
s
e
s
s
i
o
n
 
h
e
i
g
h
t
-
t
o
-
s
c
r
e
e
n
 
m
u
l
t
i
p
l
i
e
r
 
i
n
i
t
i
a
l
i
z
e
d
 
b
y
 
a
c
t
i
v
e
 
Y
R
.
/
/
/
/
/
/
 
S
t
a
r
t
u
p
 
w
r
i
t
e
r
 
`
0
x
0
0
6
D
1
B
D
D
`
 
s
t
o
r
e
s
 
e
x
a
c
t
l
y
 
`
0
x
3
F
C
2
5
E
5
3
7
4
3
4
4
9
6
0
`
.
p
u
b
 
c
o
n
s
t
 
S
T
A
N
D
A
R
D
_
A
D
J
U
S
T
_
F
O
R
_
Z
_
M
U
L
T
I
P
L
I
E
R
:
 
N
a
t
i
v
e
F
6
4
B
i
t
s
 
=
 
 
 
 
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
f
c
2
_
5
e
5
3
_
7
4
3
4
_
4
9
6
0
)
;
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
)
]
p
u
b
 
e
n
u
m
 
X
8
7
O
r
d
e
r
i
n
g
 
{
 
 
 
 
L
e
s
s
,
 
 
 
 
E
q
u
a
l
,
 
 
 
 
G
r
e
a
t
e
r
,
}
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
,
 
E
r
r
o
r
)
]
p
u
b
 
e
n
u
m
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
 
{
 
 
 
 
#
[
e
r
r
o
r
(
"
{
f
o
r
m
a
t
}
 
N
a
N
 
o
r
 
i
n
f
i
n
i
t
y
 
i
s
 
o
u
t
s
i
d
e
 
t
h
e
 
v
e
r
i
f
i
e
d
 
x
8
7
 
d
o
m
a
i
n
"
)
]
 
 
 
 
N
o
n
F
i
n
i
t
e
I
n
p
u
t
 
{
 
f
o
r
m
a
t
:
 
&
'
s
t
a
t
i
c
 
s
t
r
 
}
,
 
 
 
 
#
[
e
r
r
o
r
(
"
{
f
o
r
m
a
t
}
 
o
v
e
r
f
l
o
w
 
i
s
 
o
u
t
s
i
d
e
 
t
h
e
 
v
e
r
i
f
i
e
d
 
x
8
7
 
d
o
m
a
i
n
"
)
]
 
 
 
 
S
t
o
r
e
O
v
e
r
f
l
o
w
 
{
 
f
o
r
m
a
t
:
 
&
'
s
t
a
t
i
c
 
s
t
r
 
}
,
 
 
 
 
#
[
e
r
r
o
r
(
"
x
8
7
 
d
i
v
i
s
i
o
n
 
b
y
 
z
e
r
o
 
i
s
 
o
u
t
s
i
d
e
 
t
h
e
 
v
e
r
i
f
i
e
d
 
f
i
n
i
t
e
 
d
o
m
a
i
n
"
)
]
 
 
 
 
D
i
v
i
s
i
o
n
B
y
Z
e
r
o
,
 
 
 
 
#
[
e
r
r
o
r
(
"
x
8
7
 
i
n
t
e
g
e
r
 
c
o
n
v
e
r
s
i
o
n
 
i
s
 
o
u
t
s
i
d
e
 
t
h
e
 
v
e
r
i
f
i
e
d
 
s
i
g
n
e
d
 
6
4
-
b
i
t
 
d
o
m
a
i
n
"
)
]
 
 
 
 
I
n
t
e
g
e
r
C
o
n
v
e
r
s
i
o
n
,
}
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
)
]
p
u
b
 
s
t
r
u
c
t
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
s
i
g
n
:
 
b
o
o
l
,
 
 
 
 
e
x
p
o
n
e
n
t
:
 
i
3
2
,
 
 
 
 
s
i
g
n
i
f
i
c
a
n
d
:
 
u
6
4
,
}
i
m
p
l
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
c
o
n
s
t
 
f
n
 
z
e
r
o
(
s
i
g
n
:
 
b
o
o
l
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
,
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
o
n
e
n
t
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
i
f
i
c
a
n
d
:
 
0
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
c
o
n
s
t
 
f
n
 
i
s
_
z
e
r
o
(
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
i
g
n
i
f
i
c
a
n
d
 
=
=
 
0
 
 
 
 
}
 
 
 
 
/
/
/
 
F
L
D
 
n
o
r
m
a
l
i
z
e
s
 
a
 
f
i
n
i
t
e
 
m
e
m
o
r
y
 
s
u
b
n
o
r
m
a
l
 
i
n
 
t
h
e
 
w
i
d
e
r
 
x
8
7
 
e
x
p
o
n
e
n
t
 
r
a
n
g
e
.
 
 
 
 
/
/
/
 
`
l
e
a
s
t
_
e
x
p
o
n
e
n
t
`
 
n
a
m
e
s
 
t
h
e
 
v
a
l
u
e
 
o
f
 
t
h
e
 
f
r
a
c
t
i
o
n
'
s
 
l
e
a
s
t
 
s
i
g
n
i
f
i
c
a
n
t
 
b
i
t
.
 
 
 
 
f
n
 
f
r
o
m
_
s
u
b
n
o
r
m
a
l
(
s
i
g
n
:
 
b
o
o
l
,
 
f
r
a
c
t
i
o
n
:
 
u
6
4
,
 
l
e
a
s
t
_
e
x
p
o
n
e
n
t
:
 
i
3
2
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
_
n
e
!
(
f
r
a
c
t
i
o
n
,
 
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
t
o
p
 
=
 
6
3
 
-
 
f
r
a
c
t
i
o
n
.
l
e
a
d
i
n
g
_
z
e
r
o
s
(
)
;
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
,
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
o
n
e
n
t
:
 
l
e
a
s
t
_
e
x
p
o
n
e
n
t
 
+
 
t
o
p
 
a
s
 
i
3
2
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
i
f
i
c
a
n
d
:
 
f
r
a
c
t
i
o
n
 
<
<
 
(
5
2
 
-
 
t
o
p
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
f
n
 
m
a
g
n
i
t
u
d
e
_
c
m
p
(
s
e
l
f
,
 
r
h
s
:
 
S
e
l
f
)
 
-
>
 
O
r
d
e
r
i
n
g
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
e
x
p
o
n
e
n
t
 
 
 
 
 
 
 
 
 
 
 
 
.
c
m
p
(
&
r
h
s
.
e
x
p
o
n
e
n
t
)
 
 
 
 
 
 
 
 
 
 
 
 
.
t
h
e
n
_
w
i
t
h
(
|
|
 
s
e
l
f
.
s
i
g
n
i
f
i
c
a
n
d
.
c
m
p
(
&
r
h
s
.
s
i
g
n
i
f
i
c
a
n
d
)
)
 
 
 
 
}
}
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
D
e
f
a
u
l
t
)
]
p
u
b
 
s
t
r
u
c
t
 
X
8
7
C
h
o
p
5
3
;
i
m
p
l
 
X
8
7
C
h
o
p
5
3
 
{
 
 
 
 
p
u
b
 
f
n
 
l
o
a
d
_
i
3
2
(
v
a
l
u
e
:
 
i
3
2
)
 
-
>
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
X
8
7
V
a
l
u
e
:
:
z
e
r
o
(
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
s
i
g
n
 
=
 
v
a
l
u
e
.
i
s
_
n
e
g
a
t
i
v
e
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
g
n
i
t
u
d
e
 
=
 
v
a
l
u
e
.
u
n
s
i
g
n
e
d
_
a
b
s
(
)
 
a
s
 
u
6
4
;
 
 
 
 
 
 
 
 
l
e
t
 
t
o
p
 
=
 
6
3
 
-
 
m
a
g
n
i
t
u
d
e
.
l
e
a
d
i
n
g
_
z
e
r
o
s
(
)
;
 
 
 
 
 
 
 
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
,
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
o
n
e
n
t
:
 
t
o
p
 
a
s
 
i
3
2
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
i
f
i
c
a
n
d
:
 
m
a
g
n
i
t
u
d
e
 
<
<
 
(
5
2
 
-
 
t
o
p
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
l
o
a
d
_
f
3
2
(
b
i
t
s
:
 
N
a
t
i
v
e
F
3
2
B
i
t
s
)
 
-
>
 
R
e
s
u
l
t
<
X
8
7
V
a
l
u
e
,
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
a
w
 
=
 
b
i
t
s
.
b
i
t
s
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
i
g
n
 
=
 
r
a
w
 
>
>
 
3
1
 
!
=
 
0
;
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
o
n
e
n
t
 
=
 
(
r
a
w
 
>
>
 
2
3
)
 
&
 
0
x
f
f
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
c
t
i
o
n
 
=
 
r
a
w
 
&
 
0
x
0
0
7
f
_
f
f
f
f
;
 
 
 
 
 
 
 
 
i
f
 
e
x
p
o
n
e
n
t
 
=
=
 
0
x
f
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
N
o
n
F
i
n
i
t
e
I
n
p
u
t
 
{
 
f
o
r
m
a
t
:
 
"
f
3
2
"
 
}
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
e
x
p
o
n
e
n
t
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
f
r
a
c
t
i
o
n
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
X
8
7
V
a
l
u
e
:
:
z
e
r
o
(
s
i
g
n
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
X
8
7
V
a
l
u
e
:
:
f
r
o
m
_
s
u
b
n
o
r
m
a
l
(
s
i
g
n
,
 
u
6
4
:
:
f
r
o
m
(
f
r
a
c
t
i
o
n
)
,
 
-
1
4
9
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
O
k
(
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
,
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
o
n
e
n
t
:
 
e
x
p
o
n
e
n
t
 
a
s
 
i
3
2
 
-
 
1
2
7
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
i
f
i
c
a
n
d
:
 
(
(
1
_
u
6
4
 
<
<
 
2
3
)
 
|
 
f
r
a
c
t
i
o
n
 
a
s
 
u
6
4
)
 
<
<
 
2
9
,
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
l
o
a
d
_
f
6
4
(
b
i
t
s
:
 
N
a
t
i
v
e
F
6
4
B
i
t
s
)
 
-
>
 
R
e
s
u
l
t
<
X
8
7
V
a
l
u
e
,
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
a
w
 
=
 
b
i
t
s
.
b
i
t
s
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
i
g
n
 
=
 
r
a
w
 
>
>
 
6
3
 
!
=
 
0
;
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
o
n
e
n
t
 
=
 
(
r
a
w
 
>
>
 
5
2
)
 
&
 
0
x
7
f
f
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
c
t
i
o
n
 
=
 
r
a
w
 
&
 
0
x
0
0
0
f
_
f
f
f
f
_
f
f
f
f
_
f
f
f
f
;
 
 
 
 
 
 
 
 
i
f
 
e
x
p
o
n
e
n
t
 
=
=
 
0
x
7
f
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
N
o
n
F
i
n
i
t
e
I
n
p
u
t
 
{
 
f
o
r
m
a
t
:
 
"
f
6
4
"
 
}
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
e
x
p
o
n
e
n
t
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
f
r
a
c
t
i
o
n
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
X
8
7
V
a
l
u
e
:
:
z
e
r
o
(
s
i
g
n
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
X
8
7
V
a
l
u
e
:
:
f
r
o
m
_
s
u
b
n
o
r
m
a
l
(
s
i
g
n
,
 
f
r
a
c
t
i
o
n
,
 
-
1
0
7
4
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
O
k
(
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
,
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
o
n
e
n
t
:
 
e
x
p
o
n
e
n
t
 
a
s
 
i
3
2
 
-
 
1
0
2
3
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
i
f
i
c
a
n
d
:
 
(
1
_
u
6
4
 
<
<
 
5
2
)
 
|
 
f
r
a
c
t
i
o
n
,
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
n
e
g
(
v
a
l
u
e
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
:
 
!
v
a
l
u
e
.
s
i
g
n
,
 
 
 
 
 
 
 
 
 
 
 
 
.
.
v
a
l
u
e
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
a
d
d
(
l
h
s
:
 
X
8
7
V
a
l
u
e
,
 
r
h
s
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
i
f
 
l
h
s
.
i
s
_
z
e
r
o
(
)
 
&
&
 
r
h
s
.
i
s
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
X
8
7
V
a
l
u
e
:
:
z
e
r
o
(
l
h
s
.
s
i
g
n
 
&
&
 
r
h
s
.
s
i
g
n
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
l
h
s
.
i
s
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
r
h
s
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
r
h
s
.
i
s
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
l
h
s
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
h
i
g
h
 
=
 
l
h
s
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
l
o
w
 
=
 
r
h
s
;
 
 
 
 
 
 
 
 
i
f
 
h
i
g
h
.
e
x
p
o
n
e
n
t
 
<
 
l
o
w
.
e
x
p
o
n
e
n
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
d
:
:
m
e
m
:
:
s
w
a
p
(
&
m
u
t
 
h
i
g
h
,
 
&
m
u
t
 
l
o
w
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
o
n
e
n
t
_
g
a
p
 
=
 
(
h
i
g
h
.
e
x
p
o
n
e
n
t
 
-
 
l
o
w
.
e
x
p
o
n
e
n
t
)
 
a
s
 
u
3
2
;
 
 
 
 
 
 
 
 
l
e
t
 
h
i
g
h
_
e
x
t
e
n
d
e
d
 
=
 
h
i
g
h
.
s
i
g
n
i
f
i
c
a
n
d
 
<
<
 
3
;
 
 
 
 
 
 
 
 
l
e
t
 
l
o
w
_
e
x
t
e
n
d
e
d
 
=
 
s
h
i
f
t
_
r
i
g
h
t
_
j
a
m
_
u
6
4
(
l
o
w
.
s
i
g
n
i
f
i
c
a
n
d
 
<
<
 
3
,
 
e
x
p
o
n
e
n
t
_
g
a
p
)
;
 
 
 
 
 
 
 
 
i
f
 
h
i
g
h
.
s
i
g
n
 
=
=
 
l
o
w
.
s
i
g
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
u
m
 
=
 
h
i
g
h
_
e
x
t
e
n
d
e
d
 
+
 
l
o
w
_
e
x
t
e
n
d
e
d
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
x
p
o
n
e
n
t
 
=
 
h
i
g
h
.
e
x
p
o
n
e
n
t
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
s
u
m
 
&
 
(
E
X
T
E
N
D
E
D
_
T
O
P
 
<
<
 
1
)
 
!
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
m
 
=
 
s
h
i
f
t
_
r
i
g
h
t
_
j
a
m
_
u
6
4
(
s
u
m
,
 
1
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
o
n
e
n
t
 
+
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
c
h
o
p
_
e
x
t
e
n
d
e
d
(
h
i
g
h
.
s
i
g
n
,
 
e
x
p
o
n
e
n
t
,
 
s
u
m
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
h
i
g
h
_
e
x
t
e
n
d
e
d
 
=
=
 
l
o
w
_
e
x
t
e
n
d
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
X
8
7
V
a
l
u
e
:
:
z
e
r
o
(
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
(
s
i
g
n
,
 
m
u
t
 
d
i
f
f
e
r
e
n
c
e
)
 
=
 
i
f
 
h
i
g
h
_
e
x
t
e
n
d
e
d
 
>
 
l
o
w
_
e
x
t
e
n
d
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
(
h
i
g
h
.
s
i
g
n
,
 
h
i
g
h
_
e
x
t
e
n
d
e
d
 
-
 
l
o
w
_
e
x
t
e
n
d
e
d
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
(
l
o
w
.
s
i
g
n
,
 
l
o
w
_
e
x
t
e
n
d
e
d
 
-
 
h
i
g
h
_
e
x
t
e
n
d
e
d
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
t
o
p
 
=
 
6
3
 
-
 
d
i
f
f
e
r
e
n
c
e
.
l
e
a
d
i
n
g
_
z
e
r
o
s
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
n
o
r
m
a
l
i
z
e
 
=
 
5
5
 
-
 
t
o
p
;
 
 
 
 
 
 
 
 
d
i
f
f
e
r
e
n
c
e
 
<
<
=
 
n
o
r
m
a
l
i
z
e
;
 
 
 
 
 
 
 
 
c
h
o
p
_
e
x
t
e
n
d
e
d
(
s
i
g
n
,
 
h
i
g
h
.
e
x
p
o
n
e
n
t
 
-
 
n
o
r
m
a
l
i
z
e
 
a
s
 
i
3
2
,
 
d
i
f
f
e
r
e
n
c
e
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
s
u
b
(
l
h
s
:
 
X
8
7
V
a
l
u
e
,
 
r
h
s
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
a
d
d
(
l
h
s
,
 
S
e
l
f
:
:
n
e
g
(
r
h
s
)
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
m
u
l
(
l
h
s
:
 
X
8
7
V
a
l
u
e
,
 
r
h
s
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
i
f
 
l
h
s
.
i
s
_
z
e
r
o
(
)
 
|
|
 
r
h
s
.
i
s
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
X
8
7
V
a
l
u
e
:
:
z
e
r
o
(
l
h
s
.
s
i
g
n
 
^
 
r
h
s
.
s
i
g
n
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
p
r
o
d
u
c
t
 
=
 
l
h
s
.
s
i
g
n
i
f
i
c
a
n
d
 
a
s
 
u
1
2
8
 
*
 
r
h
s
.
s
i
g
n
i
f
i
c
a
n
d
 
a
s
 
u
1
2
8
;
 
 
 
 
 
 
 
 
l
e
t
 
t
o
p
 
=
 
1
2
7
 
-
 
p
r
o
d
u
c
t
.
l
e
a
d
i
n
g
_
z
e
r
o
s
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
h
i
f
t
 
=
 
t
o
p
 
-
 
5
5
;
 
 
 
 
 
 
 
 
l
e
t
 
e
x
t
e
n
d
e
d
 
=
 
s
h
i
f
t
_
r
i
g
h
t
_
j
a
m
_
u
1
2
8
(
p
r
o
d
u
c
t
,
 
s
h
i
f
t
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
o
n
e
n
t
 
=
 
l
h
s
.
e
x
p
o
n
e
n
t
 
+
 
r
h
s
.
e
x
p
o
n
e
n
t
 
+
 
(
t
o
p
 
a
s
 
i
3
2
 
-
 
1
0
4
)
;
 
 
 
 
 
 
 
 
c
h
o
p
_
e
x
t
e
n
d
e
d
(
l
h
s
.
s
i
g
n
 
^
 
r
h
s
.
s
i
g
n
,
 
e
x
p
o
n
e
n
t
,
 
e
x
t
e
n
d
e
d
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
d
i
v
(
l
h
s
:
 
X
8
7
V
a
l
u
e
,
 
r
h
s
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
R
e
s
u
l
t
<
X
8
7
V
a
l
u
e
,
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
i
f
 
r
h
s
.
i
s
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
D
i
v
i
s
i
o
n
B
y
Z
e
r
o
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
l
h
s
.
i
s
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
X
8
7
V
a
l
u
e
:
:
z
e
r
o
(
l
h
s
.
s
i
g
n
 
^
 
r
h
s
.
s
i
g
n
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
q
u
o
t
i
e
n
t
 
=
 
(
(
l
h
s
.
s
i
g
n
i
f
i
c
a
n
d
 
a
s
 
u
1
2
8
)
 
<
<
 
6
4
)
 
/
 
r
h
s
.
s
i
g
n
i
f
i
c
a
n
d
 
a
s
 
u
1
2
8
;
 
 
 
 
 
 
 
 
l
e
t
 
t
o
p
 
=
 
1
2
7
 
-
 
q
u
o
t
i
e
n
t
.
l
e
a
d
i
n
g
_
z
e
r
o
s
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
h
i
f
t
 
=
 
t
o
p
 
-
 
5
2
;
 
 
 
 
 
 
 
 
O
k
(
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
:
 
l
h
s
.
s
i
g
n
 
^
 
r
h
s
.
s
i
g
n
,
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
o
n
e
n
t
:
 
l
h
s
.
e
x
p
o
n
e
n
t
 
-
 
r
h
s
.
e
x
p
o
n
e
n
t
 
+
 
(
t
o
p
 
a
s
 
i
3
2
 
-
 
6
4
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
i
f
i
c
a
n
d
:
 
(
q
u
o
t
i
e
n
t
 
>
>
 
s
h
i
f
t
)
 
a
s
 
u
6
4
,
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
c
o
m
p
a
r
e
(
l
h
s
:
 
X
8
7
V
a
l
u
e
,
 
r
h
s
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
X
8
7
O
r
d
e
r
i
n
g
 
{
 
 
 
 
 
 
 
 
/
/
 
Z
e
r
o
 
h
a
s
 
t
o
 
b
e
 
s
e
t
t
l
e
d
 
b
e
f
o
r
e
 
`
m
a
g
n
i
t
u
d
e
_
c
m
p
`
,
 
w
h
i
c
h
 
o
r
d
e
r
s
 
o
n
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
e
x
p
o
n
e
n
t
 
f
i
r
s
t
.
 
A
 
z
e
r
o
 
c
a
r
r
i
e
s
 
e
x
p
o
n
e
n
t
 
0
,
 
s
o
 
c
o
m
p
a
r
i
n
g
 
i
t
 
a
g
a
i
n
s
t
 
a
 
 
 
 
 
 
 
 
/
/
 
v
a
l
u
e
 
b
e
l
o
w
 
1
 
—
 
w
h
o
s
e
 
e
x
p
o
n
e
n
t
 
i
s
 
n
e
g
a
t
i
v
e
 
—
 
w
o
u
l
d
 
o
t
h
e
r
w
i
s
e
 
r
e
p
o
r
t
 
 
 
 
 
 
 
 
/
/
 
t
h
a
t
 
v
a
l
u
e
 
a
s
 
t
h
e
 
S
M
A
L
L
E
R
 
o
n
e
.
 
`
F
C
O
M
`
 
a
g
a
i
n
s
t
 
`
+
0
.
0
`
 
i
s
 
e
x
a
c
t
l
y
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
s
h
a
p
e
 
e
v
e
r
y
 
u
n
i
t
-
i
n
t
e
r
v
a
l
 
p
r
o
b
a
b
i
l
i
t
y
 
g
a
t
e
 
u
s
e
s
,
 
s
o
 
t
h
i
s
 
i
s
 
n
o
t
 
a
 
 
 
 
 
 
 
 
/
/
 
c
o
r
n
e
r
 
c
a
s
e
.
 
 
 
 
 
 
 
 
m
a
t
c
h
 
(
l
h
s
.
i
s
_
z
e
r
o
(
)
,
 
r
h
s
.
i
s
_
z
e
r
o
(
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
(
t
r
u
e
,
 
t
r
u
e
)
 
=
>
 
r
e
t
u
r
n
 
X
8
7
O
r
d
e
r
i
n
g
:
:
E
q
u
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
(
t
r
u
e
,
 
f
a
l
s
e
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
i
f
 
r
h
s
.
s
i
g
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
O
r
d
e
r
i
n
g
:
:
G
r
e
a
t
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
O
r
d
e
r
i
n
g
:
:
L
e
s
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
(
f
a
l
s
e
,
 
t
r
u
e
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
i
f
 
l
h
s
.
s
i
g
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
O
r
d
e
r
i
n
g
:
:
L
e
s
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
O
r
d
e
r
i
n
g
:
:
G
r
e
a
t
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
(
f
a
l
s
e
,
 
f
a
l
s
e
)
 
=
>
 
{
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
o
r
d
e
r
i
n
g
 
=
 
i
f
 
l
h
s
.
s
i
g
n
 
!
=
 
r
h
s
.
s
i
g
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
h
s
.
s
i
g
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
r
d
e
r
i
n
g
:
:
L
e
s
s
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
r
d
e
r
i
n
g
:
:
G
r
e
a
t
e
r
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
a
g
n
i
t
u
d
e
 
=
 
l
h
s
.
m
a
g
n
i
t
u
d
e
_
c
m
p
(
r
h
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
h
s
.
s
i
g
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
a
g
n
i
t
u
d
e
.
r
e
v
e
r
s
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
a
g
n
i
t
u
d
e
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
m
a
t
c
h
 
o
r
d
e
r
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
r
d
e
r
i
n
g
:
:
L
e
s
s
 
=
>
 
X
8
7
O
r
d
e
r
i
n
g
:
:
L
e
s
s
,
 
 
 
 
 
 
 
 
 
 
 
 
O
r
d
e
r
i
n
g
:
:
E
q
u
a
l
 
=
>
 
X
8
7
O
r
d
e
r
i
n
g
:
:
E
q
u
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
O
r
d
e
r
i
n
g
:
:
G
r
e
a
t
e
r
 
=
>
 
X
8
7
O
r
d
e
r
i
n
g
:
:
G
r
e
a
t
e
r
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
    /// A positive integer as `FSTP m32real` stores it under the chop control
    /// word: 24 significant bits, truncated toward zero.
    ///
    /// The rounding is the store's, not this method's: the integer's exact
    /// extended value goes through [`Self::store_f32`], so one owner decides
    /// what a store chops.
    pub fn store_positive_u32_as_f32_bits(magnitude: u32) -> u32 {
        if magnitude == 0 {
            return NativeF32Bits::POSITIVE_ZERO.bits();
        }
        let top = 31 - magnitude.leading_zeros();
        let value = X87Value {
            sign: false,
            exponent: top as i32,
            significand: u64::from(magnitude) << (52 - top),
        };
        // A magnitude below 2^32 has an exponent below 32, so the store
        // neither overflows nor goes subnormal.
        Self::store_f32_masked_chop(value).bits()
    }

 
 
 
 
p
u
b
 
f
n
 
s
t
o
r
e
_
f
3
2
(
v
a
l
u
e
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
R
e
s
u
l
t
<
N
a
t
i
v
e
F
3
2
B
i
t
s
,
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
i
g
n
 
=
 
u
3
2
:
:
f
r
o
m
(
v
a
l
u
e
.
s
i
g
n
)
 
<
<
 
3
1
;
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
i
s
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
s
i
g
n
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
>
 
1
2
7
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
S
t
o
r
e
O
v
e
r
f
l
o
w
 
{
 
f
o
r
m
a
t
:
 
"
f
3
2
"
 
}
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
<
 
-
1
2
6
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
O
r
i
g
i
n
a
l
 
F
S
T
P
 
m
3
2
r
e
a
l
 
(
7
0
B
8
1
2
)
,
 
m
a
s
k
e
d
 
P
C
5
3
/
c
h
o
p
:
 
d
i
s
c
a
r
d
 
a
l
l
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
i
t
s
 
b
e
l
o
w
 
2
^
-
1
4
9
,
 
p
r
e
s
e
r
v
i
n
g
 
t
h
e
 
s
i
g
n
 
e
v
e
n
 
w
h
e
n
 
n
o
n
e
 
r
e
m
a
i
n
.
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
N
a
t
i
v
e
 
c
o
m
p
a
r
i
s
o
n
:
 
t
o
o
l
s
/
s
p
a
t
i
a
l
_
o
r
a
c
l
e
/
x
8
7
_
s
u
b
n
o
r
m
a
l
_
p
r
i
m
i
t
i
v
e
s
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
c
t
i
o
n
 
=
 
i
f
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
<
 
-
1
4
9
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
0
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
v
a
l
u
e
.
s
i
g
n
i
f
i
c
a
n
d
 
>
>
 
(
2
9
 
+
 
(
-
1
2
6
 
-
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
)
 
a
s
 
u
3
2
)
)
 
a
s
 
u
3
2
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
s
i
g
n
 
|
 
f
r
a
c
t
i
o
n
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
o
n
e
n
t
 
=
 
(
(
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
+
 
1
2
7
)
 
a
s
 
u
3
2
)
 
<
<
 
2
3
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
c
t
i
o
n
 
=
 
(
(
v
a
l
u
e
.
s
i
g
n
i
f
i
c
a
n
d
 
>
>
 
2
9
)
 
a
s
 
u
3
2
)
 
&
 
0
x
0
0
7
f
_
f
f
f
f
;
 
 
 
 
 
 
 
 
O
k
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
s
i
g
n
 
|
 
e
x
p
o
n
e
n
t
 
|
 
f
r
a
c
t
i
o
n
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
M
a
s
k
e
d
 
`
F
S
T
[
P
]
 
m
3
2
r
e
a
l
`
 
u
n
d
e
r
 
t
h
e
 
n
a
t
i
v
e
 
c
h
o
p
 
c
o
n
t
r
o
l
 
w
o
r
d
 
`
0
x
0
E
7
F
`
.
 
 
 
 
/
/
/
 
F
i
n
i
t
e
 
o
v
e
r
f
l
o
w
 
s
t
o
r
e
s
 
s
i
g
n
e
d
 
m
a
x
i
m
u
m
 
f
i
n
i
t
e
,
 
r
a
t
h
e
r
 
t
h
a
n
 
i
n
f
i
n
i
t
y
.
 
 
 
 
/
/
/
 
O
r
i
g
i
n
a
l
 
`
4
8
9
1
D
4
`
 
s
p
i
l
l
s
 
i
n
 
`
t
o
o
l
s
/
s
p
a
t
i
a
l
_
o
r
a
c
l
e
/
e
s
t
i
m
a
t
e
d
_
d
a
m
a
g
e
`
 
 
 
 
/
/
/
 
c
o
v
e
r
 
b
o
t
h
 
o
v
e
r
f
l
o
w
 
s
i
g
n
s
.
 
T
h
e
 
f
a
l
l
i
b
l
e
 
s
t
o
r
a
g
e
 
A
P
I
 
r
e
m
a
i
n
s
 
s
e
p
a
r
a
t
e
.
 
 
 
 
p
u
b
 
f
n
 
s
t
o
r
e
_
f
3
2
_
m
a
s
k
e
d
_
c
h
o
p
(
v
a
l
u
e
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
N
a
t
i
v
e
F
3
2
B
i
t
s
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
S
e
l
f
:
:
s
t
o
r
e
_
f
3
2
(
v
a
l
u
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
b
i
t
s
)
 
=
>
 
b
i
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
S
t
o
r
e
O
v
e
r
f
l
o
w
 
{
 
f
o
r
m
a
t
:
 
"
f
3
2
"
 
}
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
(
u
3
2
:
:
f
r
o
m
(
v
a
l
u
e
.
s
i
g
n
)
 
<
<
 
3
1
)
 
|
 
0
x
7
f
7
f
_
f
f
f
f
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
o
r
)
 
=
>
 
u
n
r
e
a
c
h
a
b
l
e
!
(
"
u
n
e
x
p
e
c
t
e
d
 
f
i
n
i
t
e
 
f
3
2
 
s
t
o
r
e
 
e
r
r
o
r
:
 
{
e
r
r
o
r
}
"
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
s
t
o
r
e
_
f
6
4
(
v
a
l
u
e
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
R
e
s
u
l
t
<
N
a
t
i
v
e
F
6
4
B
i
t
s
,
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
i
g
n
 
=
 
u
6
4
:
:
f
r
o
m
(
v
a
l
u
e
.
s
i
g
n
)
 
<
<
 
6
3
;
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
i
s
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
s
i
g
n
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
>
 
1
0
2
3
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
S
t
o
r
e
O
v
e
r
f
l
o
w
 
{
 
f
o
r
m
a
t
:
 
"
f
6
4
"
 
}
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
<
 
-
1
0
2
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
O
r
i
g
i
n
a
l
 
F
S
T
P
 
m
6
4
r
e
a
l
 
(
4
B
1
0
F
6
)
 
h
a
s
 
t
h
e
 
s
a
m
e
 
c
h
o
p
 
p
o
l
i
c
y
 
a
t
 
2
^
-
1
0
7
4
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
c
t
i
o
n
 
=
 
i
f
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
<
 
-
1
0
7
4
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
0
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
u
e
.
s
i
g
n
i
f
i
c
a
n
d
 
>
>
 
(
-
1
0
2
2
 
-
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
)
 
a
s
 
u
3
2
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
s
i
g
n
 
|
 
f
r
a
c
t
i
o
n
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
o
n
e
n
t
 
=
 
(
(
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
+
 
1
0
2
3
)
 
a
s
 
u
6
4
)
 
<
<
 
5
2
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
c
t
i
o
n
 
=
 
v
a
l
u
e
.
s
i
g
n
i
f
i
c
a
n
d
 
&
 
0
x
0
0
0
f
_
f
f
f
f
_
f
f
f
f
_
f
f
f
f
;
 
 
 
 
 
 
 
 
O
k
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
s
i
g
n
 
|
 
e
x
p
o
n
e
n
t
 
|
 
f
r
a
c
t
i
o
n
)
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
f
t
o
l
_
i
6
4
(
v
a
l
u
e
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
R
e
s
u
l
t
<
i
6
4
,
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
i
s
_
z
e
r
o
(
)
 
|
|
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
<
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
0
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
>
 
6
3
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
I
n
t
e
g
e
r
C
o
n
v
e
r
s
i
o
n
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
a
g
n
i
t
u
d
e
 
=
 
i
f
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
<
=
 
5
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
(
v
a
l
u
e
.
s
i
g
n
i
f
i
c
a
n
d
 
>
>
 
(
5
2
 
-
 
v
a
l
u
e
.
e
x
p
o
n
e
n
t
)
)
 
a
s
 
u
1
2
8
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
h
i
f
t
 
=
 
(
v
a
l
u
e
.
e
x
p
o
n
e
n
t
 
-
 
5
2
)
 
a
s
 
u
3
2
;
 
 
 
 
 
 
 
 
 
 
 
 
(
v
a
l
u
e
.
s
i
g
n
i
f
i
c
a
n
d
 
a
s
 
u
1
2
8
)
 
<
<
 
s
h
i
f
t
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
i
f
 
v
a
l
u
e
.
s
i
g
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
m
a
g
n
i
t
u
d
e
 
>
 
(
1
_
u
1
2
8
 
<
<
 
6
3
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
I
n
t
e
g
e
r
C
o
n
v
e
r
s
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
m
a
g
n
i
t
u
d
e
 
=
=
 
1
_
u
1
2
8
 
<
<
 
6
3
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
i
6
4
:
:
M
I
N
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
-
(
m
a
g
n
i
t
u
d
e
 
a
s
 
i
6
4
)
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
m
a
g
n
i
t
u
d
e
 
>
 
i
6
4
:
:
M
A
X
 
a
s
 
u
1
2
8
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
I
n
t
e
g
e
r
C
o
n
v
e
r
s
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
m
a
g
n
i
t
u
d
e
 
a
s
 
i
6
4
)
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
N
a
t
i
v
e
 
`
M
a
t
h
:
:
f
t
o
l
 
7
C
5
F
0
0
`
 
w
h
e
n
 
i
t
s
 
c
a
l
l
e
r
 
c
o
n
s
u
m
e
s
 
o
n
l
y
 
E
A
X
.
 
 
 
 
/
/
/
 
`
F
I
S
T
P
 
q
w
o
r
d
`
 
f
i
r
s
t
 
c
o
n
v
e
r
t
s
 
t
o
w
a
r
d
 
z
e
r
o
 
t
o
 
s
i
g
n
e
d
6
4
;
 
n
a
r
r
o
w
i
n
g
 
k
e
e
p
s
 
 
 
 
/
/
/
 
i
t
s
 
l
o
w
3
2
 
b
i
t
s
.
 
M
a
s
k
e
d
 
i
n
v
a
l
i
d
 
c
o
n
v
e
r
s
i
o
n
 
s
t
o
r
e
s
 
`
i
6
4
:
:
M
I
N
`
,
 
w
h
o
s
e
 
l
o
w
 
 
 
 
/
/
/
 
d
w
o
r
d
 
i
s
 
z
e
r
o
.
 
O
n
l
y
 
t
h
a
t
 
f
i
n
i
t
e
 
c
o
n
v
e
r
s
i
o
n
 
e
r
r
o
r
 
t
a
k
e
s
 
t
h
i
s
 
p
a
t
h
.
 
 
 
 
/
/
/
 
O
r
i
g
i
n
a
l
 
c
o
n
v
e
r
s
i
o
n
/
o
u
t
p
u
t
 
p
a
i
r
s
:
 
`
t
o
o
l
s
/
s
p
a
t
i
a
l
_
o
r
a
c
l
e
/
e
s
t
i
m
a
t
e
d
_
d
a
m
a
g
e
`
.
 
 
 
 
p
u
b
 
f
n
 
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
(
v
a
l
u
e
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
i
3
2
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
S
e
l
f
:
:
f
t
o
l
_
i
6
4
(
v
a
l
u
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
i
n
t
e
g
e
r
)
 
=
>
 
i
n
t
e
g
e
r
 
a
s
 
i
3
2
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
I
n
t
e
g
e
r
C
o
n
v
e
r
s
i
o
n
)
 
=
>
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
o
r
)
 
=
>
 
u
n
r
e
a
c
h
a
b
l
e
!
(
"
u
n
e
x
p
e
c
t
e
d
 
f
i
n
i
t
e
 
i
n
t
e
g
e
r
 
c
o
n
v
e
r
s
i
o
n
 
e
r
r
o
r
:
 
{
e
r
r
o
r
}
"
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
[
`
S
e
l
f
:
:
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
`
]
 
o
f
 
a
 
b
i
n
a
r
y
6
4
 
o
p
e
r
a
n
d
.
 
A
 
N
a
N
 
o
r
 
i
n
f
i
n
i
t
y
 
 
 
 
/
/
/
 
c
o
n
v
e
r
t
s
 
t
o
 
t
h
e
 
i
n
t
e
g
e
r
 
i
n
d
e
f
i
n
i
t
e
,
 
w
h
o
s
e
 
l
o
w
 
d
w
o
r
d
 
i
s
 
z
e
r
o
.
 
 
 
 
p
u
b
 
f
n
 
f
t
o
l
_
f
6
4
_
l
o
w
_
m
a
s
k
e
d
(
v
a
l
u
e
:
 
f
6
4
)
 
-
>
 
i
3
2
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
v
a
l
u
e
.
t
o
_
b
i
t
s
(
)
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
_
o
r
(
0
,
 
S
e
l
f
:
:
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
)
 
 
 
 
}
}
/
/
/
 
`
F
L
D
 
m
3
2
`
 
o
f
 
o
n
e
 
b
i
n
a
r
y
3
2
 
o
p
e
r
a
n
d
,
 
`
F
A
D
D
 
m
3
2
`
 
o
f
 
t
h
e
 
o
t
h
e
r
 
a
n
d
 
`
F
S
T
P
 
m
3
2
`
,
/
/
/
 
f
o
r
 
t
w
o
 
n
o
n
-
n
e
g
a
t
i
v
e
 
f
i
n
i
t
e
 
o
p
e
r
a
n
d
s
:
 
t
h
e
i
r
 
e
x
a
c
t
 
s
u
m
 
t
r
u
n
c
a
t
e
d
 
t
o
 
b
i
n
a
r
y
3
2
,
/
/
/
 
c
o
m
p
u
t
e
d
 
o
n
 
t
h
e
 
h
o
s
t
 
f
o
r
 
p
a
t
h
-
s
e
a
r
c
h
 
h
o
t
 
l
o
o
p
s
.
/
/
/
/
/
/
 
T
r
u
n
c
a
t
i
n
g
 
t
h
e
 
e
x
a
c
t
 
s
u
m
 
t
o
 
5
3
 
b
i
t
s
 
a
n
d
 
t
h
e
n
 
t
o
 
b
i
n
a
r
y
3
2
 
t
r
u
n
c
a
t
e
s
 
i
t
 
t
o
/
/
/
 
b
i
n
a
r
y
3
2
 
o
n
c
e
.
 
T
h
e
 
h
o
s
t
'
s
 
b
i
n
a
r
y
6
4
 
s
u
m
 
i
s
 
e
x
a
c
t
 
u
n
l
e
s
s
 
t
h
e
 
o
p
e
r
a
n
d
s
'
/
/
/
 
e
x
p
o
n
e
n
t
s
 
d
i
f
f
e
r
 
b
y
 
m
o
r
e
 
t
h
a
n
 
2
9
.
 
T
h
e
n
 
n
e
i
t
h
e
r
 
o
p
e
r
a
n
d
 
h
a
s
 
a
 
b
i
t
 
2
4
 
t
o
 
2
9
/
/
/
 
p
l
a
c
e
s
 
b
e
l
o
w
 
t
h
e
 
s
u
m
'
s
 
l
e
a
d
i
n
g
 
b
i
t
,
 
s
o
 
t
h
e
 
r
o
u
n
d
i
n
g
 
o
f
 
t
h
e
 
b
i
n
a
r
y
6
4
 
s
u
m
/
/
/
 
c
a
n
n
o
t
 
c
a
r
r
y
 
i
n
t
o
 
t
h
e
 
2
4
 
b
i
t
s
 
b
i
n
a
r
y
3
2
 
k
e
e
p
s
,
 
a
n
d
 
t
r
u
n
c
a
t
i
n
g
 
t
h
a
t
 
s
u
m
/
/
/
 
g
i
v
e
s
 
t
h
e
 
s
a
m
e
 
r
e
s
u
l
t
.
 
A
 
s
u
m
 
p
a
s
t
 
b
i
n
a
r
y
3
2
'
s
 
r
a
n
g
e
 
s
t
o
r
e
s
 
t
h
e
 
l
a
r
g
e
s
t
/
/
/
 
f
i
n
i
t
e
 
v
a
l
u
e
,
 
a
s
 
t
h
e
 
m
a
s
k
e
d
 
s
t
o
r
e
 
d
o
e
s
.
 
D
e
b
u
g
 
b
u
i
l
d
s
 
c
h
e
c
k
 
e
v
e
r
y
 
r
e
s
u
l
t
/
/
/
 
a
g
a
i
n
s
t
 
[
`
X
8
7
C
h
o
p
5
3
`
]
.
p
u
b
(
c
r
a
t
e
)
 
f
n
 
c
h
o
p
_
s
u
m
_
f
3
2
(
l
h
s
:
 
f
3
2
,
 
r
h
s
:
 
f
3
2
)
 
-
>
 
f
3
2
 
{
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
!
(
l
h
s
 
>
=
 
0
.
0
 
&
&
 
r
h
s
 
>
=
 
0
.
0
 
&
&
 
l
h
s
.
i
s
_
f
i
n
i
t
e
(
)
 
&
&
 
r
h
s
.
i
s
_
f
i
n
i
t
e
(
)
)
;
 
 
 
 
l
e
t
 
s
u
m
 
=
 
f
6
4
:
:
f
r
o
m
(
l
h
s
)
 
+
 
f
6
4
:
:
f
r
o
m
(
r
h
s
)
;
 
 
 
 
l
e
t
 
n
e
a
r
e
s
t
 
=
 
s
u
m
 
a
s
 
f
3
2
;
 
 
 
 
l
e
t
 
s
u
m
3
2
 
=
 
i
f
 
f
6
4
:
:
f
r
o
m
(
n
e
a
r
e
s
t
)
 
>
 
s
u
m
 
{
 
 
 
 
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
n
e
a
r
e
s
t
.
t
o
_
b
i
t
s
(
)
 
-
 
1
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
n
e
a
r
e
s
t
 
 
 
 
}
;
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
u
m
3
2
.
t
o
_
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
_
m
a
s
k
e
d
_
c
h
o
p
(
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
l
h
s
.
t
o
_
b
i
t
s
(
)
)
)
.
e
x
p
e
c
t
(
"
f
i
n
i
t
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
r
h
s
.
t
o
_
b
i
t
s
(
)
)
)
.
e
x
p
e
c
t
(
"
f
i
n
i
t
e
"
)
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
 
 
 
 
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
"
{
l
h
s
:
e
}
 
+
 
{
r
h
s
:
e
}
"
 
 
 
 
)
;
 
 
 
 
s
u
m
3
2
}
/
/
/
 
A
c
t
i
v
e
 
`
g
a
m
e
m
d
.
e
x
e
`
 
`
S
q
r
t
_
A
p
p
r
o
x
`
 
(
`
0
x
0
0
4
C
A
C
4
0
`
)
.
/
/
/
/
/
/
 
T
h
e
 
h
e
l
p
e
r
 
f
i
r
s
t
 
s
t
o
r
e
s
 
i
t
s
 
f
i
n
i
t
e
 
p
o
s
i
t
i
v
e
 
i
n
p
u
t
 
a
s
 
a
n
 
x
8
7
-
c
h
o
p
p
e
d
 
`
f
3
2
`
,
/
/
/
 
t
h
e
n
 
i
n
d
e
x
e
s
 
t
h
e
 
r
e
t
a
i
l
 
1
6
,
3
8
4
-
e
n
t
r
y
 
m
a
n
t
i
s
s
a
 
t
a
b
l
e
 
(
[
`
s
q
r
t
_
a
p
p
r
o
x
_
b
i
t
s
`
]
)
.
p
u
b
 
f
n
 
s
q
r
t
_
a
p
p
r
o
x
_
f
3
2
(
v
a
l
u
e
:
 
X
8
7
V
a
l
u
e
)
 
-
>
 
R
e
s
u
l
t
<
N
a
t
i
v
e
F
3
2
B
i
t
s
,
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
>
 
{
 
 
 
 
l
e
t
 
m
a
g
n
i
t
u
d
e
 
=
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
v
a
l
u
e
)
?
.
b
i
t
s
(
)
 
&
 
0
x
7
f
f
f
_
f
f
f
f
;
 
 
 
 
i
f
 
m
a
g
n
i
t
u
d
e
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
P
O
S
I
T
I
V
E
_
Z
E
R
O
)
;
 
 
 
 
}
 
 
 
 
O
k
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
s
q
r
t
_
a
p
p
r
o
x
_
b
i
t
s
(
m
a
g
n
i
t
u
d
e
)
)
)
}
/
/
/
 
T
h
e
 
t
a
b
l
e
 
s
t
e
p
 
o
f
 
`
S
q
r
t
_
A
p
p
r
o
x
`
 
(
`
0
x
0
0
4
C
A
C
4
0
`
)
 
o
n
 
t
h
e
 
b
i
t
s
 
o
f
 
a
 
n
o
n
z
e
r
o
/
/
/
 
`
f
3
2
`
,
 
w
h
o
s
e
 
s
i
g
n
 
i
t
 
i
g
n
o
r
e
s
:
 
a
n
 
o
d
d
 
e
x
p
o
n
e
n
t
 
b
o
r
r
o
w
s
 
a
 
f
a
c
t
o
r
 
o
f
 
t
w
o
 
i
n
t
o
/
/
/
 
t
h
e
 
s
i
g
n
i
f
i
c
a
n
d
,
 
t
h
e
 
t
o
p
 
1
4
 
b
i
t
s
 
o
f
 
t
h
a
t
 
i
n
d
e
x
 
t
h
e
 
m
a
n
t
i
s
s
a
 
t
a
b
l
e
,
 
a
n
d
 
t
h
e
/
/
/
 
e
x
p
o
n
e
n
t
 
i
s
 
h
a
l
v
e
d
 
a
r
i
t
h
m
e
t
i
c
a
l
l
y
.
 
C
a
l
l
e
r
s
 
a
n
s
w
e
r
 
a
 
z
e
r
o
 
i
n
p
u
t
 
t
h
e
m
s
e
l
v
e
s
.
/
/
/
 
T
h
e
 
r
a
n
d
o
m
-
m
a
p
 
g
e
n
e
r
a
t
o
r
 
c
a
l
l
s
 
i
t
 
u
n
d
e
r
 
i
t
s
 
o
w
n
 
f
l
o
a
t
 
m
o
d
e
l
 
t
o
o
.
p
u
b
(
c
r
a
t
e
)
 
f
n
 
s
q
r
t
_
a
p
p
r
o
x
_
b
i
t
s
(
b
i
t
s
:
 
u
3
2
)
 
-
>
 
u
3
2
 
{
 
 
 
 
l
e
t
 
m
u
t
 
m
a
n
t
i
s
s
a
 
=
 
b
i
t
s
 
&
 
0
x
0
0
7
f
_
f
f
f
f
;
 
 
 
 
l
e
t
 
u
n
b
i
a
s
e
d
 
=
 
(
(
b
i
t
s
 
>
>
 
2
3
)
 
&
 
0
x
f
f
)
 
a
s
 
i
3
2
 
-
 
1
2
7
;
 
 
 
 
i
f
 
u
n
b
i
a
s
e
d
 
&
 
1
 
!
=
 
0
 
{
 
 
 
 
 
 
 
 
m
a
n
t
i
s
s
a
 
|
=
 
0
x
0
0
8
0
_
0
0
0
0
;
 
 
 
 
}
 
 
 
 
l
e
t
 
h
a
l
f
_
e
x
p
o
n
e
n
t
 
=
 
u
n
b
i
a
s
e
d
 
>
>
 
1
;
    sqrt_approx_table()[(mantissa >> 10) as usize]
        .wrapping_add(((half_exponent + 127) as u32) << 23)
}
/
/
/
 
O
n
e
 
e
n
t
r
y
 
o
f
 
`
S
q
r
t
_
A
p
p
r
o
x
`
'
s
 
1
6
,
3
8
4
-
e
n
t
r
y
 
m
a
n
t
i
s
s
a
 
t
a
b
l
e
 
(
`
0
x
0
0
8
6
5
0
B
C
`
)
.
/
/
/
/
/
/
 
T
h
e
 
t
a
b
l
e
 
i
s
 
p
u
r
e
 
a
r
i
t
h
m
e
t
i
c
,
 
s
o
 
i
t
 
i
s
 
c
o
m
p
u
t
e
d
 
r
a
t
h
e
r
 
t
h
a
n
 
s
h
i
p
p
e
d
:
 
i
n
d
e
x
/
/
/
 
`
i
`
 
e
n
c
o
d
e
s
 
a
 
s
i
g
n
i
f
i
c
a
n
d
,
 
a
n
d
 
t
h
e
 
e
n
t
r
y
 
i
s
 
t
h
e
 
t
r
u
n
c
a
t
e
d
 
m
a
n
t
i
s
s
a
 
o
f
 
i
t
s
/
/
/
 
s
q
u
a
r
e
 
r
o
o
t
.
 
N
o
t
 
s
h
i
p
p
i
n
g
 
i
t
 
a
l
s
o
 
k
e
e
p
s
 
t
h
e
 
r
e
t
a
i
l
 
b
y
t
e
s
 
o
u
t
 
o
f
 
t
h
i
s
 
r
e
p
o
.
/
/
/
 
`
m
a
p
:
:
r
m
g
:
:
s
q
r
t
_
t
a
b
l
e
`
 
c
h
e
c
k
s
 
a
l
l
 
1
6
,
3
8
4
 
e
n
t
r
i
e
s
 
a
g
a
i
n
s
t
 
t
h
e
 
p
l
a
y
e
r
'
s
 
o
w
n
/
/
/
 
`
g
a
m
e
m
d
.
e
x
e
`
 
(
`
#
[
i
g
n
o
r
e
]
`
d
,
 
i
t
 
n
e
e
d
s
 
`
R
A
2
_
D
I
R
`
)
.
p
u
b
(
c
r
a
t
e
)
 
f
n
 
s
q
r
t
_
a
p
p
r
o
x
_
t
a
b
l
e
_
e
n
t
r
y
(
i
n
d
e
x
:
 
u
3
2
)
 
-
>
 
u
3
2
 
{
 
 
 
 
l
e
t
 
s
i
g
n
i
f
i
c
a
n
d
 
=
 
i
f
 
i
n
d
e
x
 
<
 
8
1
9
2
 
{
 
 
 
 
 
 
 
 
/
/
 
E
v
e
n
 
e
x
p
o
n
e
n
t
:
 
t
h
e
 
s
i
g
n
i
f
i
c
a
n
d
 
l
i
e
s
 
i
n
 
[
1
,
 
2
)
.
 
 
 
 
 
 
 
 
1
.
0
 
+
 
f
6
4
:
:
f
r
o
m
(
i
n
d
e
x
)
 
/
 
8
1
9
2
.
0
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
/
/
 
O
d
d
 
e
x
p
o
n
e
n
t
:
 
t
h
e
 
i
m
p
l
i
c
i
t
 
b
i
t
 
i
s
 
s
e
t
,
 
s
o
 
i
t
 
l
i
e
s
 
i
n
 
[
2
,
 
4
)
.
 
 
 
 
 
 
 
 
2
.
0
 
*
 
(
1
.
0
 
+
 
f
6
4
:
:
f
r
o
m
(
i
n
d
e
x
 
-
 
8
1
9
2
)
 
/
 
8
1
9
2
.
0
)
 
 
 
 
}
;
 
 
 
 
/
/
 
T
h
e
 
r
o
o
t
 
a
l
w
a
y
s
 
l
a
n
d
s
 
i
n
 
[
1
,
 
2
)
,
 
s
o
 
t
h
e
 
e
x
p
o
n
e
n
t
 
f
i
e
l
d
 
i
s
 
z
e
r
o
 
a
n
d
 
o
n
l
y
 
 
 
 
/
/
 
t
h
e
 
m
a
n
t
i
s
s
a
 
v
a
r
i
e
s
.
 
 
 
 
(
(
s
i
g
n
i
f
i
c
a
n
d
.
s
q
r
t
(
)
 
-
 
1
.
0
)
 
*
 
8
_
3
8
8
_
6
0
8
.
0
)
 
a
s
 
u
3
2
}

/// The number of entries in `Sqrt_Approx`'s mantissa table.
const SQRT_TABLE_LEN: usize = 16_384;

/// The mantissa table, computed once and read by every root.
///
/// The source of truth is [`sqrt_approx_table_entry`]; the entries are pure
/// arithmetic, so the table never changes and needs no invalidation.
fn sqrt_approx_table() -> &'static [u32] {
    static TABLE: crate::util::sync::OnceLock<Box<[u32]>> = crate::util::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        (0..SQRT_TABLE_LEN as u32)
            .map(sqrt_approx_table_entry)
            .collect::<Vec<u32>>()
            .into()
    })
}

/// `Sqrt_Approx` (`0x004CAC40`) on a squared distance, without the x87 round
/// trip.
///
/// The native helper stores its argument as a binary32 — `FSTP m32real` under
/// the chop control word, 24 significant bits, truncated toward zero — and
/// reads the mantissa table with the top 14 of those bits. An integer square
/// is exact in binary64, so the store keeps its top 24 bits and drops the rest,
/// and the table index reads none of the dropped bits: the same root comes out
/// of the integer alone. The sign is ignored, as the native helper ignores it.
pub(crate) fn sqrt_approx_square_bits(squares: i32) -> u32 {
    let bits = X87Chop53::store_positive_u32_as_f32_bits(squares.unsigned_abs());
    if bits == 0 {
        return NativeF32Bits::POSITIVE_ZERO.bits();
    }
    sqrt_approx_bits(bits)
}
/
/
/
 
E
v
a
l
u
a
t
e
 
t
h
e
 
n
a
t
i
v
e
 
h
e
i
g
h
t
-
t
o
-
s
c
r
e
e
n
 
c
o
n
v
e
r
s
i
o
n
 
w
i
t
h
 
a
n
 
i
n
j
e
c
t
e
d
 
m
u
l
t
i
p
l
i
e
r
.
/
/
/
/
/
/
 
g
a
m
e
m
d
-
d
e
r
i
v
e
d
:
 
a
c
t
i
v
e
 
Y
R
 
`
T
a
c
t
i
c
a
l
_
_
A
d
j
u
s
t
F
o
r
Z
`
 
a
t
 
`
0
x
0
0
6
D
2
0
E
0
`
 
m
u
l
t
i
p
l
i
e
s
/
/
/
 
s
i
g
n
e
d
 
w
o
r
l
d
 
Z
 
b
y
 
t
h
e
 
s
t
a
r
t
u
p
-
o
w
n
e
d
 
f
a
c
t
o
r
,
 
a
d
d
s
 
o
n
e
 
a
t
 
Z
 
>
=
 
7
2
8
,
 
a
d
d
s
 
0
.
5
,
/
/
/
 
t
h
e
n
 
c
o
n
v
e
r
t
s
 
w
i
t
h
 
x
8
7
 
`
f
t
o
l
`
 
u
n
d
e
r
 
5
3
-
b
i
t
/
t
r
u
n
c
a
t
e
-
t
o
w
a
r
d
-
z
e
r
o
 
c
o
n
t
r
o
l
.
p
u
b
 
f
n
 
a
d
j
u
s
t
_
f
o
r
_
z
_
w
i
t
h
_
m
u
l
t
i
p
l
i
e
r
(
 
 
 
 
w
o
r
l
d
_
z
:
 
i
3
2
,
 
 
 
 
m
u
l
t
i
p
l
i
e
r
:
 
N
a
t
i
v
e
F
6
4
B
i
t
s
,
)
 
-
>
 
R
e
s
u
l
t
<
i
3
2
,
 
N
a
t
i
v
e
X
8
7
E
r
r
o
r
>
 
{
 
 
 
 
l
e
t
 
p
r
o
d
u
c
t
 
=
 
X
8
7
C
h
o
p
5
3
:
:
m
u
l
(
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
i
3
2
(
w
o
r
l
d
_
z
)
,
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
m
u
l
t
i
p
l
i
e
r
)
?
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
c
o
r
r
e
c
t
i
o
n
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
i
3
2
(
i
3
2
:
:
f
r
o
m
(
w
o
r
l
d
_
z
 
>
=
 
A
D
J
U
S
T
_
F
O
R
_
Z
_
T
H
R
E
S
H
O
L
D
_
L
E
P
T
O
N
S
)
)
;
 
 
 
 
l
e
t
 
c
o
r
r
e
c
t
e
d
 
=
 
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
p
r
o
d
u
c
t
,
 
c
o
r
r
e
c
t
i
o
n
)
;
 
 
 
 
l
e
t
 
b
i
a
s
e
d
 
=
 
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
c
o
r
r
e
c
t
e
d
,
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
H
A
L
F
)
?
)
;
 
 
 
 
O
k
(
X
8
7
C
h
o
p
5
3
:
:
f
t
o
l
_
i
6
4
(
b
i
a
s
e
d
)
?
 
a
s
 
i
3
2
)
}
/
/
/
 
E
v
a
l
u
a
t
e
 
a
c
t
i
v
e
 
Y
R
'
s
 
s
t
a
n
d
a
r
d
-
s
e
s
s
i
o
n
 
h
e
i
g
h
t
-
t
o
-
s
c
r
e
e
n
 
c
o
n
v
e
r
s
i
o
n
.
/
/
/
/
/
/
 
T
h
e
 
e
v
a
l
u
a
t
i
o
n
 
r
u
n
s
 
o
n
 
t
h
e
 
x
8
7
 
e
v
a
l
u
a
t
o
r
,
 
w
h
i
c
h
 
e
v
e
r
y
 
p
l
a
c
e
d
 
o
b
j
e
c
t
'
s
/
/
/
 
s
c
r
e
e
n
 
p
o
i
n
t
 
a
s
k
s
 
f
o
r
 
e
a
c
h
 
f
r
a
m
e
,
 
s
o
 
t
h
e
 
Z
 
v
a
l
u
e
s
 
b
e
l
o
w
/
/
/
 
[
`
A
D
J
U
S
T
_
F
O
R
_
Z
_
T
A
B
L
E
_
L
E
N
`
]
 
(
t
e
r
r
a
i
n
 
u
p
 
t
o
 
l
e
v
e
l
 
1
2
7
 
a
n
d
 
e
v
e
r
y
 
f
l
i
g
h
t
/
/
/
 
h
e
i
g
h
t
)
 
a
r
e
 
l
o
o
k
e
d
 
u
p
 
i
n
 
a
 
t
a
b
l
e
 
o
f
 
t
h
e
 
s
a
m
e
 
e
v
a
l
u
a
t
i
o
n
s
.
p
u
b
 
f
n
 
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
w
o
r
l
d
_
z
:
 
i
3
2
)
 
-
>
 
i
3
2
 
{
 
 
 
 
s
t
a
t
i
c
 
T
A
B
L
E
:
 
c
r
a
t
e
:
:
u
t
i
l
:
:
s
y
n
c
:
:
O
n
c
e
L
o
c
k
<
B
o
x
<
[
i
3
2
]
>
>
 
=
 
c
r
a
t
e
:
:
u
t
i
l
:
:
s
y
n
c
:
:
O
n
c
e
L
o
c
k
:
:
n
e
w
(
)
;
 
 
 
 
l
e
t
 
O
k
(
i
n
d
e
x
)
 
=
 
u
s
i
z
e
:
:
t
r
y
_
f
r
o
m
(
w
o
r
l
d
_
z
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
_
e
v
a
l
u
a
t
e
d
(
w
o
r
l
d
_
z
)
;
 
 
 
 
}
;
 
 
 
 
i
f
 
i
n
d
e
x
 
>
=
 
A
D
J
U
S
T
_
F
O
R
_
Z
_
T
A
B
L
E
_
L
E
N
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
_
e
v
a
l
u
a
t
e
d
(
w
o
r
l
d
_
z
)
;
 
 
 
 
}
 
 
 
 
T
A
B
L
E
.
g
e
t
_
o
r
_
i
n
i
t
(
|
|
 
{
 
 
 
 
 
 
 
 
(
0
.
.
A
D
J
U
S
T
_
F
O
R
_
Z
_
T
A
B
L
E
_
L
E
N
 
a
s
 
i
3
2
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
_
e
v
a
l
u
a
t
e
d
)
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
 
 
 
 
}
)
[
i
n
d
e
x
]
}
/
/
/
 
T
h
e
 
Z
 
v
a
l
u
e
s
 
[
`
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
`
]
 
l
o
o
k
s
 
u
p
 
i
n
s
t
e
a
d
 
o
f
 
e
v
a
l
u
a
t
i
n
g
.
c
o
n
s
t
 
A
D
J
U
S
T
_
F
O
R
_
Z
_
T
A
B
L
E
_
L
E
N
:
 
u
s
i
z
e
 
=
 
1
6
_
3
8
4
;
f
n
 
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
_
e
v
a
l
u
a
t
e
d
(
w
o
r
l
d
_
z
:
 
i
3
2
)
 
-
>
 
i
3
2
 
{
 
 
 
 
a
d
j
u
s
t
_
f
o
r
_
z
_
w
i
t
h
_
m
u
l
t
i
p
l
i
e
r
(
w
o
r
l
d
_
z
,
 
S
T
A
N
D
A
R
D
_
A
D
J
U
S
T
_
F
O
R
_
Z
_
M
U
L
T
I
P
L
I
E
R
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
t
h
e
 
v
e
r
i
f
i
e
d
 
f
i
n
i
t
e
 
s
t
a
n
d
a
r
d
 
m
u
l
t
i
p
l
i
e
r
 
m
a
p
s
 
e
v
e
r
y
 
i
3
2
 
Z
 
i
n
t
o
 
i
3
2
"
)
}
/
/
/
 
`
C
o
o
r
d
S
t
r
u
c
t
_
_
D
i
s
t
a
n
c
e
3
D
`
 
0
x
0
0
4
1
C
3
8
0
 
—
 
t
h
e
 
3
D
 
l
e
p
t
o
n
 
d
i
s
t
a
n
c
e
 
e
v
e
r
y
 
n
a
t
i
v
e
/
/
/
 
c
o
o
r
d
i
n
a
t
e
 
c
o
m
p
a
r
i
s
o
n
 
g
o
e
s
 
t
h
r
o
u
g
h
.
/
/
/
/
/
/
 
T
h
e
 
b
o
d
y
 
s
q
u
a
r
e
s
 
a
n
d
 
s
u
m
s
 
t
h
e
 
t
h
r
e
e
 
d
e
l
t
a
s
 
o
n
 
t
h
e
 
x
8
7
 
s
t
a
c
k
,
 
s
t
o
r
e
s
 
t
h
e
 
s
u
m
/
/
/
 
t
o
 
*
*
f
3
2
*
*
,
 
r
u
n
s
 
[
`
s
q
r
t
_
a
p
p
r
o
x
_
f
3
2
`
]
 
(
t
h
e
 
1
4
-
b
i
t
 
t
a
b
l
e
 
l
o
o
k
u
p
 
a
t
/
/
/
 
0
x
0
0
4
C
A
C
4
0
)
,
 
t
h
e
n
 
t
r
u
n
c
a
t
e
s
 
t
h
r
o
u
g
h
 
`
M
a
t
h
_
_
f
t
o
l
`
.
 
T
h
e
 
a
p
p
r
o
x
i
m
a
t
i
o
n
 
a
n
d
 
t
h
e
/
/
/
 
t
r
u
n
c
a
t
i
o
n
 
b
o
t
h
 
m
a
t
t
e
r
:
 
c
a
l
l
e
r
s
 
c
o
m
p
a
r
e
 
t
h
e
 
w
h
o
l
e
-
l
e
p
t
o
n
 
r
e
s
u
l
t
,
 
s
o
 
t
w
o
/
/
/
 
o
b
j
e
c
t
s
 
w
h
o
s
e
 
t
r
u
e
 
d
i
s
t
a
n
c
e
s
 
d
i
f
f
e
r
 
i
n
 
t
h
e
 
f
r
a
c
t
i
o
n
 
t
i
e
,
 
a
n
d
 
t
h
e
/
/
/
 
a
p
p
r
o
x
i
m
a
t
i
o
n
'
s
 
~
3
e
-
5
 
r
e
l
a
t
i
v
e
 
e
r
r
o
r
 
c
a
n
 
m
o
v
e
 
t
h
a
t
 
t
i
e
 
b
y
 
o
n
e
 
l
e
p
t
o
n
.
/
/
/
 
S
u
b
s
t
i
t
u
t
i
n
g
 
a
n
 
e
x
a
c
t
 
i
n
t
e
g
e
r
 
s
q
u
a
r
e
 
r
o
o
t
 
s
i
l
e
n
t
l
y
 
c
h
a
n
g
e
s
 
w
h
i
c
h
 
o
b
j
e
c
t
 
w
i
n
s
/
/
/
 
t
h
o
s
e
 
c
o
m
p
a
r
i
s
o
n
s
.
p
u
b
 
f
n
 
d
i
s
t
a
n
c
e
_
3
d
_
l
e
p
t
o
n
s
(
l
h
s
:
 
[
i
3
2
;
 
3
]
,
 
r
h
s
:
 
[
i
3
2
;
 
3
]
)
 
-
>
 
i
3
2
 
{
 
 
 
 
s
q
r
t
_
a
p
p
r
o
x
_
l
e
n
g
t
h
(
[
0
,
 
1
,
 
2
]
.
m
a
p
(
|
a
x
i
s
|
 
l
h
s
[
a
x
i
s
]
.
w
r
a
p
p
i
n
g
_
s
u
b
(
r
h
s
[
a
x
i
s
]
)
)
)
}
/
/
/
 
T
h
e
 
x
8
7
 
l
e
n
g
t
h
 
n
a
t
i
v
e
 
d
i
s
t
a
n
c
e
s
 
t
a
k
e
:
 
e
a
c
h
 
c
o
m
p
o
n
e
n
t
 
`
F
I
L
D
`
e
d
,
 
s
q
u
a
r
e
d
 
a
n
d
/
/
/
 
a
d
d
e
d
 
i
n
 
`
c
o
m
p
o
n
e
n
t
s
`
 
o
r
d
e
r
 
(
`
(
c
0
*
c
0
 
+
 
c
1
*
c
1
)
 
+
 
c
2
*
c
2
`
)
,
 
t
h
e
 
s
u
m
 
t
h
r
o
u
g
h
/
/
/
 
[
`
s
q
r
t
_
a
p
p
r
o
x
_
f
3
2
`
]
 
a
n
d
 
t
h
e
 
r
o
o
t
 
t
h
r
o
u
g
h
 
`
M
a
t
h
:
:
f
t
o
l
 
@
 
0
x
0
0
7
C
5
F
0
0
`
 
a
s
 
a
/
/
/
 
c
a
l
l
e
r
 
r
e
a
d
i
n
g
 
E
A
X
 
(
[
`
X
8
7
C
h
o
p
5
3
:
:
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
`
]
)
.
 
C
a
l
l
e
r
s
 
n
a
r
r
o
w
/
/
/
 
t
h
e
 
r
e
s
u
l
t
 
a
s
 
t
h
e
i
r
 
n
a
t
i
v
e
 
s
i
t
e
 
d
o
e
s
.
 
S
q
u
a
r
e
s
 
o
f
 
i
3
2
 
c
o
m
p
o
n
e
n
t
s
 
s
u
m
 
b
e
l
o
w
/
/
/
 
2
^
6
6
,
 
s
o
 
t
h
e
 
f
3
2
 
s
t
o
r
e
 
n
e
v
e
r
 
o
v
e
r
f
l
o
w
s
.
p
u
b
 
f
n
 
s
q
r
t
_
a
p
p
r
o
x
_
l
e
n
g
t
h
(
c
o
m
p
o
n
e
n
t
s
:
 
i
m
p
l
 
I
n
t
o
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
i
3
2
>
)
 
-
>
 
i
3
2
 
{
 
 
 
 
l
e
t
 
m
u
t
 
c
o
m
p
o
n
e
n
t
s
 
=
 
c
o
m
p
o
n
e
n
t
s
.
i
n
t
o
_
i
t
e
r
(
)
.
m
a
p
(
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
i
3
2
)
;
 
 
 
 
l
e
t
 
f
i
r
s
t
 
=
 
c
o
m
p
o
n
e
n
t
s
 
 
 
 
 
 
 
 
.
n
e
x
t
(
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
a
 
l
e
n
g
t
h
 
h
a
s
 
a
t
 
l
e
a
s
t
 
o
n
e
 
c
o
m
p
o
n
e
n
t
"
)
;
 
 
 
 
l
e
t
 
s
q
u
a
r
e
d
 
=
 
c
o
m
p
o
n
e
n
t
s
.
f
o
l
d
(
X
8
7
C
h
o
p
5
3
:
:
m
u
l
(
f
i
r
s
t
,
 
f
i
r
s
t
)
,
 
|
s
u
m
,
 
c
o
m
p
o
n
e
n
t
|
 
{
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
s
u
m
,
 
X
8
7
C
h
o
p
5
3
:
:
m
u
l
(
c
o
m
p
o
n
e
n
t
,
 
c
o
m
p
o
n
e
n
t
)
)
 
 
 
 
}
)
;
 
 
 
 
l
e
t
 
r
o
o
t
_
b
i
t
s
 
=
 
s
q
r
t
_
a
p
p
r
o
x
_
f
3
2
(
s
q
u
a
r
e
d
)
.
e
x
p
e
c
t
(
"
a
 
s
u
m
 
o
f
 
i
3
2
 
s
q
u
a
r
e
s
 
i
s
 
a
 
f
i
n
i
t
e
 
f
3
2
"
)
;
 
 
 
 
l
e
t
 
r
o
o
t
 
=
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
r
o
o
t
_
b
i
t
s
)
.
e
x
p
e
c
t
(
"
S
q
r
t
_
A
p
p
r
o
x
 
a
l
w
a
y
s
 
r
e
t
u
r
n
s
 
a
 
f
i
n
i
t
e
 
n
o
r
m
a
l
 
o
r
 
z
e
r
o
"
)
;
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
(
r
o
o
t
)
}
/
/
/
 
`
O
b
j
e
c
t
C
l
a
s
s
:
:
D
i
s
t
a
n
c
e
 
@
 
0
x
0
0
5
F
6
3
6
0
`
 
f
r
o
m
 
a
n
 
o
b
j
e
c
t
 
a
t
 
`
f
r
o
m
`
 
t
o
 
o
n
e
 
a
t
/
/
/
 
`
t
o
`
 
(
b
o
t
h
 
t
h
e
i
r
 
`
v
t
+
0
x
4
8
`
 
c
o
o
r
d
i
n
a
t
e
s
)
:
 
`
(
d
x
²
+
d
z
²
)
+
d
y
²
`
 
t
h
r
o
u
g
h
/
/
/
 
`
S
q
r
t
_
A
p
p
r
o
x
`
 
a
n
d
 
f
t
o
l
,
 
a
s
 
[
`
d
i
s
t
a
n
c
e
_
3
d
_
l
e
p
t
o
n
s
`
]
,
 
l
e
s
s
 
`
(
W
i
d
t
h
 
+
 
H
e
i
g
h
t
)
/
/
/
 
*
 
6
4
`
 
a
n
d
 
n
o
t
 
b
e
l
o
w
 
0
 
w
h
e
n
 
t
h
e
 
t
a
r
g
e
t
 
i
s
 
a
 
b
u
i
l
d
i
n
g
 
o
f
 
t
h
a
t
 
f
o
u
n
d
a
t
i
o
n
/
/
/
 
(
`
0
x
0
0
4
5
E
C
A
0
(
0
)
`
,
 
`
0
x
0
0
4
5
E
C
9
0
`
)
.
 
N
a
t
i
v
e
 
e
x
e
c
u
t
i
o
n
:
/
/
/
 
`
t
o
o
l
s
/
t
e
a
m
_
r
e
c
r
u
i
t
_
o
r
a
c
l
e
.
p
y
`
'
s
 
`
d
i
s
t
a
n
c
e
`
 
r
o
w
s
,
 
r
e
p
l
a
y
e
d
 
i
n
/
/
/
 
`
s
i
m
:
:
t
e
a
m
_
s
c
r
i
p
t
_
v
m
:
:
r
e
c
r
u
i
t
_
o
r
a
c
l
e
_
t
e
s
t
s
`
.
p
u
b
 
f
n
 
o
b
j
e
c
t
_
d
i
s
t
a
n
c
e
(
 
 
 
 
f
r
o
m
:
 
[
i
3
2
;
 
3
]
,
 
 
 
 
t
o
:
 
[
i
3
2
;
 
3
]
,
 
 
 
 
b
u
i
l
d
i
n
g
_
f
o
u
n
d
a
t
i
o
n
:
 
O
p
t
i
o
n
<
(
i
3
2
,
 
i
3
2
)
>
,
)
 
-
>
 
i
3
2
 
{
 
 
 
 
l
e
t
 
d
i
s
t
a
n
c
e
 
=
 
d
i
s
t
a
n
c
e
_
3
d
_
l
e
p
t
o
n
s
(
[
f
r
o
m
[
0
]
,
 
f
r
o
m
[
2
]
,
 
f
r
o
m
[
1
]
]
,
 
[
t
o
[
0
]
,
 
t
o
[
2
]
,
 
t
o
[
1
]
]
)
;
 
 
 
 
l
e
s
s
_
t
a
r
g
e
t
_
f
o
u
n
d
a
t
i
o
n
(
d
i
s
t
a
n
c
e
,
 
b
u
i
l
d
i
n
g
_
f
o
u
n
d
a
t
i
o
n
)
}
/
/
/
 
`
O
b
j
e
c
t
C
l
a
s
s
:
:
D
i
s
t
a
n
c
e
_
T
o
 
@
 
0
x
0
0
5
F
6
4
4
0
`
 
b
e
t
w
e
e
n
 
t
w
o
 
G
e
t
C
o
o
r
d
s
 
X
Y
s
:
 
t
h
e
/
/
/
 
p
l
a
n
a
r
 
d
i
s
t
a
n
c
e
 
t
h
r
o
u
g
h
 
[
`
d
i
s
t
a
n
c
e
_
3
d
_
l
e
p
t
o
n
s
`
]
 
w
i
t
h
 
Z
 
z
e
r
o
e
d
,
 
l
e
s
s
 
t
h
e
/
/
/
 
t
a
r
g
e
t
 
b
u
i
l
d
i
n
g
'
s
 
f
o
u
n
d
a
t
i
o
n
 
a
s
 
i
n
 
[
`
o
b
j
e
c
t
_
d
i
s
t
a
n
c
e
`
]
.
 
T
h
e
 
f
o
u
n
d
a
t
i
o
n
/
/
/
 
h
e
i
g
h
t
 
q
u
e
r
y
 
(
`
0
x
0
0
4
5
E
C
A
0
`
)
 
r
e
c
e
i
v
e
s
 
f
a
l
s
e
,
 
s
o
 
a
 
B
i
b
 
n
e
v
e
r
 
a
d
d
s
 
t
o
 
i
t
.
p
u
b
 
f
n
 
o
b
j
e
c
t
_
p
l
a
n
a
r
_
d
i
s
t
a
n
c
e
(
 
 
 
 
f
r
o
m
:
 
[
i
3
2
;
 
2
]
,
 
 
 
 
t
o
:
 
[
i
3
2
;
 
2
]
,
 
 
 
 
b
u
i
l
d
i
n
g
_
f
o
u
n
d
a
t
i
o
n
:
 
O
p
t
i
o
n
<
(
i
3
2
,
 
i
3
2
)
>
,
)
 
-
>
 
i
3
2
 
{
 
 
 
 
l
e
t
 
d
i
s
t
a
n
c
e
 
=
 
d
i
s
t
a
n
c
e
_
3
d
_
l
e
p
t
o
n
s
(
[
f
r
o
m
[
0
]
,
 
f
r
o
m
[
1
]
,
 
0
]
,
 
[
t
o
[
0
]
,
 
t
o
[
1
]
,
 
0
]
)
;
 
 
 
 
l
e
s
s
_
t
a
r
g
e
t
_
f
o
u
n
d
a
t
i
o
n
(
d
i
s
t
a
n
c
e
,
 
b
u
i
l
d
i
n
g
_
f
o
u
n
d
a
t
i
o
n
)
}
/
/
/
 
`
(
W
i
d
t
h
 
+
 
H
e
i
g
h
t
)
 
*
 
6
4
`
 
o
f
f
 
a
 
d
i
s
t
a
n
c
e
 
w
h
o
s
e
 
t
a
r
g
e
t
 
i
s
 
a
 
b
u
i
l
d
i
n
g
 
o
f
 
t
h
a
t
/
/
/
 
f
o
u
n
d
a
t
i
o
n
,
 
n
o
t
 
b
e
l
o
w
 
0
.
f
n
 
l
e
s
s
_
t
a
r
g
e
t
_
f
o
u
n
d
a
t
i
o
n
(
d
i
s
t
a
n
c
e
:
 
i
3
2
,
 
b
u
i
l
d
i
n
g
_
f
o
u
n
d
a
t
i
o
n
:
 
O
p
t
i
o
n
<
(
i
3
2
,
 
i
3
2
)
>
)
 
-
>
 
i
3
2
 
{
 
 
 
 
m
a
t
c
h
 
b
u
i
l
d
i
n
g
_
f
o
u
n
d
a
t
i
o
n
 
{
 
 
 
 
 
 
 
 
S
o
m
e
(
(
w
i
d
t
h
,
 
h
e
i
g
h
t
)
)
 
=
>
 
d
i
s
t
a
n
c
e
.
w
r
a
p
p
i
n
g
_
s
u
b
(
(
w
i
d
t
h
 
+
 
h
e
i
g
h
t
)
 
*
 
6
4
)
.
m
a
x
(
0
)
,
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
d
i
s
t
a
n
c
e
,
 
 
 
 
}
}
f
n
 
c
h
o
p
_
e
x
t
e
n
d
e
d
(
s
i
g
n
:
 
b
o
o
l
,
 
e
x
p
o
n
e
n
t
:
 
i
3
2
,
 
e
x
t
e
n
d
e
d
:
 
u
6
4
)
 
-
>
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
l
e
t
 
s
i
g
n
i
f
i
c
a
n
d
 
=
 
e
x
t
e
n
d
e
d
 
>
>
 
3
;
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
!
(
s
i
g
n
i
f
i
c
a
n
d
 
=
=
 
0
 
|
|
 
s
i
g
n
i
f
i
c
a
n
d
 
&
 
S
I
G
N
I
F
I
C
A
N
D
_
T
O
P
 
!
=
 
0
)
;
 
 
 
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
s
i
g
n
,
 
 
 
 
 
 
 
 
e
x
p
o
n
e
n
t
,
 
 
 
 
 
 
 
 
s
i
g
n
i
f
i
c
a
n
d
,
 
 
 
 
}
}
f
n
 
s
h
i
f
t
_
r
i
g
h
t
_
j
a
m
_
u
6
4
(
v
a
l
u
e
:
 
u
6
4
,
 
d
i
s
t
a
n
c
e
:
 
u
3
2
)
 
-
>
 
u
6
4
 
{
 
 
 
 
i
f
 
d
i
s
t
a
n
c
e
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
v
a
l
u
e
 
 
 
 
}
 
e
l
s
e
 
i
f
 
d
i
s
t
a
n
c
e
 
<
 
6
4
 
{
 
 
 
 
 
 
 
 
(
v
a
l
u
e
 
>
>
 
d
i
s
t
a
n
c
e
)
 
|
 
u
6
4
:
:
f
r
o
m
(
v
a
l
u
e
 
<
<
 
(
6
4
 
-
 
d
i
s
t
a
n
c
e
)
 
!
=
 
0
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
u
6
4
:
:
f
r
o
m
(
v
a
l
u
e
 
!
=
 
0
)
 
 
 
 
}
}
f
n
 
s
h
i
f
t
_
r
i
g
h
t
_
j
a
m
_
u
1
2
8
(
v
a
l
u
e
:
 
u
1
2
8
,
 
d
i
s
t
a
n
c
e
:
 
u
3
2
)
 
-
>
 
u
6
4
 
{
 
 
 
 
i
f
 
d
i
s
t
a
n
c
e
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
v
a
l
u
e
 
a
s
 
u
6
4
 
 
 
 
}
 
e
l
s
e
 
i
f
 
d
i
s
t
a
n
c
e
 
<
 
1
2
8
 
{
 
 
 
 
 
 
 
 
(
(
v
a
l
u
e
 
>
>
 
d
i
s
t
a
n
c
e
)
 
a
s
 
u
6
4
)
 
|
 
u
6
4
:
:
f
r
o
m
(
v
a
l
u
e
 
<
<
 
(
1
2
8
 
-
 
d
i
s
t
a
n
c
e
)
 
!
=
 
0
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
u
6
4
:
:
f
r
o
m
(
v
a
l
u
e
 
!
=
 
0
)
 
 
 
 
}
}
#
[
c
f
g
(
a
l
l
(
t
e
s
t
,
 
t
e
s
t
s
_
u
t
i
l
)
)
]
m
o
d
 
t
e
s
t
s
 
{
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
c
o
m
p
a
r
e
_
o
r
d
e
r
s
_
a
g
a
i
n
s
t
_
z
e
r
o
_
b
y
_
s
i
g
n
_
n
o
t
_
e
x
p
o
n
e
n
t
(
)
 
{
 
 
 
 
 
 
 
 
u
s
e
 
s
u
p
e
r
:
:
{
N
a
t
i
v
e
F
6
4
B
i
t
s
,
 
X
8
7
C
h
o
p
5
3
,
 
X
8
7
O
r
d
e
r
i
n
g
}
;
 
 
 
 
 
 
 
 
/
/
 
`
F
C
O
M
`
 
a
g
a
i
n
s
t
 
`
+
0
.
0
`
 
i
s
 
t
h
e
 
s
h
a
p
e
 
e
v
e
r
y
 
u
n
i
t
-
i
n
t
e
r
v
a
l
 
p
r
o
b
a
b
i
l
i
t
y
 
 
 
 
 
 
 
 
/
/
 
g
a
t
e
 
u
s
e
s
.
 
`
m
a
g
n
i
t
u
d
e
_
c
m
p
`
 
o
r
d
e
r
s
 
o
n
 
t
h
e
 
e
x
p
o
n
e
n
t
 
f
i
r
s
t
,
 
a
n
d
 
a
 
z
e
r
o
 
 
 
 
 
 
 
 
/
/
 
c
a
r
r
i
e
s
 
e
x
p
o
n
e
n
t
 
0
,
 
s
o
 
b
e
f
o
r
e
 
t
h
e
 
f
i
x
 
a
 
v
a
l
u
e
 
i
n
 
`
(
0
,
 
1
)
`
 
—
 
w
h
o
s
e
 
 
 
 
 
 
 
 
/
/
 
e
x
p
o
n
e
n
t
 
i
s
 
n
e
g
a
t
i
v
e
 
—
 
c
o
m
p
a
r
e
d
 
a
s
 
t
h
e
 
S
M
A
L
L
E
R
 
o
n
e
.
 
 
 
 
 
 
 
 
l
e
t
 
z
e
r
o
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
P
O
S
I
T
I
V
E
_
Z
E
R
O
)
.
e
x
p
e
c
t
(
"
z
e
r
o
 
l
o
a
d
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
n
e
g
a
t
i
v
e
_
z
e
r
o
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
N
E
G
A
T
I
V
E
_
Z
E
R
O
)
.
e
x
p
e
c
t
(
"
z
e
r
o
 
l
o
a
d
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
h
a
l
f
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
H
A
L
F
)
.
e
x
p
e
c
t
(
"
0
.
5
 
l
o
a
d
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
i
n
u
s
_
h
a
l
f
 
=
 
X
8
7
C
h
o
p
5
3
:
:
n
e
g
(
h
a
l
f
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
h
a
l
f
,
 
z
e
r
o
)
,
 
X
8
7
O
r
d
e
r
i
n
g
:
:
G
r
e
a
t
e
r
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
z
e
r
o
,
 
h
a
l
f
)
,
 
X
8
7
O
r
d
e
r
i
n
g
:
:
L
e
s
s
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
m
i
n
u
s
_
h
a
l
f
,
 
z
e
r
o
)
,
 
X
8
7
O
r
d
e
r
i
n
g
:
:
L
e
s
s
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
z
e
r
o
,
 
m
i
n
u
s
_
h
a
l
f
)
,
 
X
8
7
O
r
d
e
r
i
n
g
:
:
G
r
e
a
t
e
r
)
;
 
 
 
 
 
 
 
 
/
/
 
x
8
7
 
t
r
e
a
t
s
 
t
h
e
 
t
w
o
 
z
e
r
o
e
s
 
a
s
 
e
q
u
a
l
.
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
z
e
r
o
,
 
n
e
g
a
t
i
v
e
_
z
e
r
o
)
,
 
X
8
7
O
r
d
e
r
i
n
g
:
:
E
q
u
a
l
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
v
a
l
u
e
 
a
t
 
o
r
 
a
b
o
v
e
 
1
 
w
a
s
 
a
l
r
e
a
d
y
 
o
r
d
e
r
e
d
 
c
o
r
r
e
c
t
l
y
;
 
k
e
e
p
 
i
t
 
p
i
n
n
e
d
.
 
 
 
 
 
 
 
 
l
e
t
 
o
n
e
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
O
N
E
)
.
e
x
p
e
c
t
(
"
1
.
0
 
l
o
a
d
s
"
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
o
n
e
,
 
z
e
r
o
)
,
 
X
8
7
O
r
d
e
r
i
n
g
:
:
G
r
e
a
t
e
r
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
h
o
s
t
_
b
i
n
a
r
y
3
2
_
s
u
m
_
t
r
u
n
c
a
t
e
s
_
a
s
_
t
h
e
_
x
8
7
_
d
o
e
s
(
)
 
{
 
 
 
 
 
 
 
 
/
/
 
E
v
e
r
y
 
e
x
p
o
n
e
n
t
 
g
a
p
 
u
p
 
t
o
 
a
n
d
 
p
a
s
t
 
t
h
e
 
b
i
n
a
r
y
6
4
 
l
i
m
i
t
,
 
w
i
t
h
 
f
u
l
l
,
 
 
 
 
 
 
 
 
/
/
 
e
m
p
t
y
 
a
n
d
 
p
s
e
u
d
o
-
r
a
n
d
o
m
 
s
i
g
n
i
f
i
c
a
n
d
s
;
 
`
c
h
o
p
_
s
u
m
_
f
3
2
`
 
a
s
s
e
r
t
s
 
e
a
c
h
 
 
 
 
 
 
 
 
/
/
 
r
e
s
u
l
t
 
a
g
a
i
n
s
t
 
`
X
8
7
C
h
o
p
5
3
`
 
i
t
s
e
l
f
.
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
e
e
d
 
=
 
0
x
9
E
3
7
_
7
9
B
9
_
u
3
2
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
n
e
x
t
 
=
 
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
e
d
 
^
=
 
s
e
e
d
 
<
<
 
1
3
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
e
d
 
^
=
 
s
e
e
d
 
>
>
 
1
7
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
e
d
 
^
=
 
s
e
e
d
 
<
<
 
5
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
e
d
 
&
 
0
x
0
0
7
f
_
f
f
f
f
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
f
o
r
 
e
x
p
o
n
e
n
t
 
i
n
 
[
1
_
u
3
2
,
 
1
0
0
,
 
1
2
7
,
 
1
5
0
,
 
2
0
0
,
 
2
5
3
]
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
g
a
p
 
i
n
 
0
.
.
=
4
0
_
u
3
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
D
o
w
n
 
t
o
 
z
e
r
o
 
e
x
p
o
n
e
n
t
s
:
 
s
u
b
n
o
r
m
a
l
 
o
p
e
r
a
n
d
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
l
o
w
_
e
x
p
o
n
e
n
t
 
=
 
e
x
p
o
n
e
n
t
.
s
a
t
u
r
a
t
i
n
g
_
s
u
b
(
g
a
p
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
h
i
g
h
,
 
l
o
w
)
 
i
n
 
[
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
0
x
0
0
7
f
_
f
f
f
f
,
 
0
x
0
0
7
f
_
f
f
f
f
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
0
,
 
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
0
x
0
0
7
f
_
f
f
f
f
,
 
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
n
e
x
t
(
)
,
 
n
e
x
t
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
n
e
x
t
(
)
,
 
n
e
x
t
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
]
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
 
=
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
e
x
p
o
n
e
n
t
 
<
<
 
2
3
 
|
 
h
i
g
h
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
 
=
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
l
o
w
_
e
x
p
o
n
e
n
t
 
<
<
 
2
3
 
|
 
l
o
w
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
c
h
o
p
_
s
u
m
_
f
3
2
(
a
,
 
b
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
c
h
o
p
_
s
u
m
_
f
3
2
(
b
,
 
a
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
u
p
e
r
:
:
c
h
o
p
_
s
u
m
_
f
3
2
(
0
.
0
,
 
0
.
0
)
.
t
o
_
b
i
t
s
(
)
,
 
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
u
p
e
r
:
:
c
h
o
p
_
s
u
m
_
f
3
2
(
0
.
0
,
 
1
.
5
)
,
 
1
.
5
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
u
p
e
r
:
:
c
h
o
p
_
s
u
m
_
f
3
2
(
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
1
)
,
 
0
.
0
)
.
t
o
_
b
i
t
s
(
)
,
 
1
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
u
p
e
r
:
:
c
h
o
p
_
s
u
m
_
f
3
2
(
f
3
2
:
:
M
A
X
,
 
f
3
2
:
:
M
A
X
)
,
 
f
3
2
:
:
M
A
X
)
;
 
 
 
 
 
 
 
 
/
/
 
R
o
u
n
d
 
t
o
 
n
e
a
r
e
s
t
 
w
o
u
l
d
 
g
i
v
e
 
0
x
3
F
8
0
2
0
C
5
 
h
e
r
e
.
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
c
h
o
p
_
s
u
m
_
f
3
2
(
1
.
0
,
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
a
8
3
_
1
2
6
f
)
)
.
t
o
_
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
3
f
8
0
_
2
0
c
4
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
u
s
e
 
s
u
p
e
r
:
:
*
;
 
 
 
 
f
n
 
f
3
2
_
v
a
l
u
e
(
b
i
t
s
:
 
u
3
2
)
 
-
>
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
b
i
t
s
)
)
.
u
n
w
r
a
p
(
)
 
 
 
 
}
 
 
 
 
f
n
 
f
6
4
_
v
a
l
u
e
(
b
i
t
s
:
 
u
6
4
)
 
-
>
 
X
8
7
V
a
l
u
e
 
{
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
b
i
t
s
)
)
.
u
n
w
r
a
p
(
)
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
s
i
g
n
e
d
_
z
e
r
o
_
r
o
u
n
d
_
t
r
i
p
s
_
w
i
t
h
o
u
t
_
c
a
n
o
n
i
c
a
l
i
z
a
t
i
o
n
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
o
s
i
t
i
v
e
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
P
O
S
I
T
I
V
E
_
Z
E
R
O
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
n
e
g
a
t
i
v
e
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
N
E
G
A
T
I
V
E
_
Z
E
R
O
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
p
o
s
i
t
i
v
e
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
0
x
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
n
e
g
a
t
i
v
e
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
0
x
8
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
p
o
s
i
t
i
v
e
,
 
n
e
g
a
t
i
v
e
)
,
 
X
8
7
O
r
d
e
r
i
n
g
:
:
E
q
u
a
l
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
X
8
7
C
h
o
p
5
3
:
:
s
u
b
(
p
o
s
i
t
i
v
e
,
 
p
o
s
i
t
i
v
e
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
0
0
0
0
_
0
0
0
0
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
i
3
2
_
t
o
_
f
3
2
_
s
t
o
r
e
_
c
h
o
p
s
_
a
t
_
t
h
e
_
2
4
_
b
i
t
_
b
o
u
n
d
a
r
y
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
o
s
i
t
i
v
e
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
i
3
2
(
1
6
_
7
7
7
_
2
1
7
)
;
 
 
 
 
 
 
 
 
l
e
t
 
n
e
g
a
t
i
v
e
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
i
3
2
(
-
1
6
_
7
7
7
_
2
1
7
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
p
o
s
i
t
i
v
e
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
0
x
4
b
8
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
n
e
g
a
t
i
v
e
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
0
x
c
b
8
0
_
0
0
0
0
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
p
c
5
3
_
a
d
d
i
t
i
o
n
_
c
h
o
p
s
_
h
a
l
f
_
u
l
p
_
a
n
d
_
k
e
e
p
s
_
f
u
l
l
_
u
l
p
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
o
n
e
 
=
 
f
6
4
_
v
a
l
u
e
(
0
x
3
f
f
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
h
a
l
f
_
u
l
p
 
=
 
f
6
4
_
v
a
l
u
e
(
0
x
3
c
a
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
u
l
l
_
u
l
p
 
=
 
f
6
4
_
v
a
l
u
e
(
0
x
3
c
b
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
6
4
(
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
o
n
e
,
 
h
a
l
f
_
u
l
p
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
3
f
f
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
6
4
(
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
o
n
e
,
 
f
u
l
l
_
u
l
p
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
3
f
f
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
1
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
s
u
b
t
r
a
c
t
i
o
n
_
a
n
d
_
d
o
u
b
l
e
_
g
r
a
v
i
t
y
_
h
a
v
e
_
e
x
p
l
i
c
i
t
_
f
3
2
_
b
o
u
n
d
a
r
i
e
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
z
e
r
o
 
=
 
f
3
2
_
v
a
l
u
e
(
0
x
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
g
r
a
v
i
t
y
 
=
 
f
3
2
_
v
a
l
u
e
(
0
x
4
0
c
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
e
r
s
i
s
t
e
n
t
 
=
 
X
8
7
C
h
o
p
5
3
:
:
s
u
b
(
z
e
r
o
,
 
g
r
a
v
i
t
y
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
e
r
s
i
s
t
e
n
t
_
b
i
t
s
 
=
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
p
e
r
s
i
s
t
e
n
t
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
r
o
b
e
 
=
 
X
8
7
C
h
o
p
5
3
:
:
s
u
b
(
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
p
e
r
s
i
s
t
e
n
t
_
b
i
t
s
)
.
u
n
w
r
a
p
(
)
,
 
g
r
a
v
i
t
y
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
p
e
r
s
i
s
t
e
n
t
_
b
i
t
s
.
b
i
t
s
(
)
,
 
0
x
c
0
c
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
p
r
o
b
e
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
0
x
c
1
4
0
_
0
0
0
0
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
m
u
l
t
i
p
l
i
c
a
t
i
o
n
_
a
n
d
_
c
o
m
p
a
r
e
_
u
s
e
_
c
h
o
p
p
e
d
_
5
3
_
b
i
t
_
v
a
l
u
e
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
h
a
l
f
 
=
 
f
6
4
_
v
a
l
u
e
(
0
x
3
f
e
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
q
u
a
r
t
e
r
 
=
 
X
8
7
C
h
o
p
5
3
:
:
m
u
l
(
h
a
l
f
,
 
h
a
l
f
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
6
4
(
q
u
a
r
t
e
r
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
3
f
d
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
q
u
a
r
t
e
r
,
 
h
a
l
f
)
,
 
X
8
7
O
r
d
e
r
i
n
g
:
:
L
e
s
s
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
d
i
v
i
s
i
o
n
_
u
s
e
s
_
c
h
o
p
p
e
d
_
5
3
_
b
i
t
_
v
a
l
u
e
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
o
n
e
 
=
 
f
6
4
_
v
a
l
u
e
(
0
x
3
f
f
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
t
h
r
e
e
 
=
 
f
6
4
_
v
a
l
u
e
(
0
x
4
0
0
8
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
t
h
i
r
d
 
=
 
X
8
7
C
h
o
p
5
3
:
:
d
i
v
(
o
n
e
,
 
t
h
r
e
e
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
6
4
(
t
h
i
r
d
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
3
f
d
5
_
5
5
5
5
_
5
5
5
5
_
5
5
5
5
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
6
4
(
X
8
7
C
h
o
p
5
3
:
:
n
e
g
(
t
h
i
r
d
)
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
b
f
d
5
_
5
5
5
5
_
5
5
5
5
_
5
5
5
5
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
d
i
v
(
o
n
e
,
 
f
6
4
_
v
a
l
u
e
(
0
x
0
0
0
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
D
i
v
i
s
i
o
n
B
y
Z
e
r
o
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
f
t
o
l
_
c
h
o
p
s
_
p
o
s
i
t
i
v
e
_
a
n
d
_
n
e
g
a
t
i
v
e
_
v
a
l
u
e
s
_
t
o
w
a
r
d
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
f
t
o
l
_
i
6
4
(
f
6
4
_
v
a
l
u
e
(
0
x
4
0
0
e
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
)
.
u
n
w
r
a
p
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
3
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
f
t
o
l
_
i
6
4
(
f
6
4
_
v
a
l
u
e
(
0
x
c
0
0
e
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
)
.
u
n
w
r
a
p
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
-
3
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
u
n
v
e
r
i
f
i
e
d
_
e
x
c
e
p
t
i
o
n
a
l
_
d
o
m
a
i
n
s
_
r
e
t
u
r
n
_
t
y
p
e
d
_
e
r
r
o
r
s
(
)
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
0
x
7
f
8
0
_
0
0
0
0
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
N
o
n
F
i
n
i
t
e
I
n
p
u
t
 
{
 
f
o
r
m
a
t
:
 
"
f
3
2
"
 
}
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
0
x
7
f
f
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
N
a
t
i
v
e
X
8
7
E
r
r
o
r
:
:
N
o
n
F
i
n
i
t
e
I
n
p
u
t
 
{
 
f
o
r
m
a
t
:
 
"
f
6
4
"
 
}
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
f
i
n
i
t
e
_
s
u
b
n
o
r
m
a
l
_
p
r
i
m
i
t
i
v
e
s
_
m
a
t
c
h
_
o
r
i
g
i
n
a
l
_
x
8
7
_
i
n
s
t
r
u
c
t
i
o
n
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
s
:
 
s
e
r
d
e
_
j
s
o
n
:
:
V
a
l
u
e
 
=
 
s
e
r
d
e
_
j
s
o
n
:
:
f
r
o
m
_
s
t
r
(
c
r
a
t
e
:
:
t
e
s
t
_
f
i
x
t
u
r
e
:
:
t
e
x
t
(
 
 
 
 
 
 
 
 
 
 
 
 
"
t
o
o
l
s
/
s
p
a
t
i
a
l
_
o
r
a
c
l
e
/
x
8
7
_
s
u
b
n
o
r
m
a
l
_
p
r
i
m
i
t
i
v
e
s
.
j
s
o
n
"
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
s
 
=
 
r
o
w
s
.
a
s
_
a
r
r
a
y
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
o
w
s
.
l
e
n
(
)
,
 
1
7
8
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
u
b
n
o
r
m
a
l
_
i
n
p
u
t
s
 
=
 
0
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
u
b
n
o
r
m
a
l
_
o
u
t
p
u
t
s
 
=
 
0
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
i
g
n
e
d
_
z
e
r
o
_
o
u
t
p
u
t
s
 
=
 
0
;
 
 
 
 
 
 
 
 
f
o
r
 
r
o
w
 
i
n
 
r
o
w
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
p
u
t
 
=
 
&
r
o
w
[
"
i
n
p
u
t
"
]
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
a
m
e
 
=
 
i
n
p
u
t
[
"
n
a
m
e
"
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
o
r
m
a
t
 
=
 
i
n
p
u
t
[
"
f
o
r
m
a
t
"
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
l
o
a
d
 
=
 
|
k
e
y
:
 
&
s
t
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
i
t
s
 
=
 
u
6
4
:
:
f
r
o
m
_
s
t
r
_
r
a
d
i
x
(
i
n
p
u
t
[
k
e
y
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
,
 
1
6
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
f
o
r
m
a
t
 
=
=
 
"
f
3
2
"
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
b
n
o
r
m
a
l
_
i
n
p
u
t
s
 
+
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
u
s
i
z
e
:
:
f
r
o
m
(
b
i
t
s
 
&
 
0
x
7
f
8
0
_
0
0
0
0
 
=
=
 
0
 
&
&
 
b
i
t
s
 
&
 
0
x
0
0
7
f
_
f
f
f
f
 
!
=
 
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
b
i
t
s
 
a
s
 
u
3
2
)
)
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
f
o
r
m
a
t
,
 
"
f
6
4
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
b
n
o
r
m
a
l
_
i
n
p
u
t
s
 
+
=
 
u
s
i
z
e
:
:
f
r
o
m
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
i
t
s
 
&
 
0
x
7
f
f
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
 
=
=
 
0
 
&
&
 
b
i
t
s
 
&
 
0
x
0
0
0
f
_
f
f
f
f
_
f
f
f
f
_
f
f
f
f
 
!
=
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
b
i
t
s
)
)
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
l
h
s
 
=
 
l
o
a
d
(
"
l
h
s
_
b
i
t
s
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
c
t
u
a
l
 
=
 
m
a
t
c
h
 
i
n
p
u
t
[
"
o
p
e
r
a
t
i
o
n
"
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
l
o
a
d
"
 
=
>
 
l
h
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
a
d
d
"
 
=
>
 
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
l
h
s
,
 
l
o
a
d
(
"
r
h
s
_
b
i
t
s
"
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
s
u
b
"
 
=
>
 
X
8
7
C
h
o
p
5
3
:
:
s
u
b
(
l
h
s
,
 
l
o
a
d
(
"
r
h
s
_
b
i
t
s
"
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
m
u
l
"
 
=
>
 
X
8
7
C
h
o
p
5
3
:
:
m
u
l
(
l
h
s
,
 
l
o
a
d
(
"
r
h
s
_
b
i
t
s
"
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
p
e
r
a
t
i
o
n
 
=
>
 
p
a
n
i
c
!
(
"
u
n
k
n
o
w
n
 
o
p
e
r
a
t
i
o
n
 
{
o
p
e
r
a
t
i
o
n
}
:
 
{
n
a
m
e
}
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
e
c
t
e
d
 
=
 
u
6
4
:
:
f
r
o
m
_
s
t
r
_
r
a
d
i
x
(
r
o
w
[
"
o
u
t
p
u
t
_
b
i
t
s
"
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
,
 
1
6
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
i
n
p
u
t
[
"
s
t
o
r
e
"
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
 
=
=
 
"
f
3
2
"
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
c
t
u
a
l
 
=
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
a
c
t
u
a
l
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
u
6
4
:
:
f
r
o
m
(
a
c
t
u
a
l
)
,
 
e
x
p
e
c
t
e
d
,
 
"
{
n
a
m
e
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
b
n
o
r
m
a
l
_
o
u
t
p
u
t
s
 
+
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
u
s
i
z
e
:
:
f
r
o
m
(
a
c
t
u
a
l
 
&
 
0
x
7
f
8
0
_
0
0
0
0
 
=
=
 
0
 
&
&
 
a
c
t
u
a
l
 
&
 
0
x
0
0
7
f
_
f
f
f
f
 
!
=
 
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
e
d
_
z
e
r
o
_
o
u
t
p
u
t
s
 
+
=
 
u
s
i
z
e
:
:
f
r
o
m
(
a
c
t
u
a
l
 
=
=
 
0
x
8
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
c
t
u
a
l
 
=
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
6
4
(
a
c
t
u
a
l
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
c
t
u
a
l
,
 
e
x
p
e
c
t
e
d
,
 
"
{
n
a
m
e
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
b
n
o
r
m
a
l
_
o
u
t
p
u
t
s
 
+
=
 
u
s
i
z
e
:
:
f
r
o
m
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
c
t
u
a
l
 
&
 
0
x
7
f
f
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
 
=
=
 
0
 
&
&
 
a
c
t
u
a
l
 
&
 
0
x
0
0
0
f
_
f
f
f
f
_
f
f
f
f
_
f
f
f
f
 
!
=
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
g
n
e
d
_
z
e
r
o
_
o
u
t
p
u
t
s
 
+
=
 
u
s
i
z
e
:
:
f
r
o
m
(
a
c
t
u
a
l
 
=
=
 
0
x
8
0
0
0
_
0
0
0
0
_
0
0
0
0
_
0
0
0
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
s
u
b
n
o
r
m
a
l
_
i
n
p
u
t
s
 
>
 
1
0
0
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
s
u
b
n
o
r
m
a
l
_
o
u
t
p
u
t
s
 
>
 
1
0
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
s
i
g
n
e
d
_
z
e
r
o
_
o
u
t
p
u
t
s
 
>
 
1
0
0
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
f
i
n
i
t
e
_
o
v
e
r
l
a
y
_
v
e
l
o
c
i
t
y
_
a
d
d
i
t
i
o
n
_
m
a
t
c
h
e
s
_
o
r
i
g
i
n
a
l
_
c
o
m
m
o
n
_
t
a
i
l
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
s
:
 
s
e
r
d
e
_
j
s
o
n
:
:
V
a
l
u
e
 
=
 
s
e
r
d
e
_
j
s
o
n
:
:
f
r
o
m
_
s
t
r
(
c
r
a
t
e
:
:
t
e
s
t
_
f
i
x
t
u
r
e
:
:
t
e
x
t
(
 
 
 
 
 
 
 
 
 
 
 
 
"
t
o
o
l
s
/
s
p
a
t
i
a
l
_
o
r
a
c
l
e
/
u
n
i
t
_
p
e
r
_
c
e
l
l
_
o
v
e
r
l
a
y
.
j
s
o
n
"
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
s
 
=
 
r
o
w
s
.
a
s
_
a
r
r
a
y
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
o
w
s
.
l
e
n
(
)
,
 
2
9
6
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
d
d
e
n
d
 
=
 
f
3
2
_
v
a
l
u
e
(
0
x
3
c
a
3
_
d
7
0
a
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
a
d
d
i
t
i
o
n
s
 
=
 
0
;
 
 
 
 
 
 
 
 
f
o
r
 
r
o
w
 
i
n
 
r
o
w
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
p
u
t
 
=
 
&
r
o
w
[
"
i
n
p
u
t
"
]
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
o
u
t
p
u
t
 
=
 
&
r
o
w
[
"
o
u
t
p
u
t
"
]
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
i
t
s
 
=
 
u
3
2
:
:
f
r
o
m
_
s
t
r
_
r
a
d
i
x
(
i
n
p
u
t
[
"
v
e
l
o
c
i
t
y
_
b
i
t
s
"
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
,
 
1
6
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
l
o
a
d
e
d
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
b
i
t
s
)
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
l
o
a
d
e
d
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
b
i
t
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
c
t
u
a
l
 
=
 
i
f
 
o
u
t
p
u
t
[
"
a
p
p
l
i
e
d
"
]
.
a
s
_
b
o
o
l
(
)
.
u
n
w
r
a
p
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
d
d
i
t
i
o
n
s
 
+
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
l
o
a
d
e
d
,
 
a
d
d
e
n
d
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
a
d
e
d
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
e
c
t
e
d
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
u
3
2
:
:
f
r
o
m
_
s
t
r
_
r
a
d
i
x
(
o
u
t
p
u
t
[
"
v
e
l
o
c
i
t
y
_
b
i
t
s
"
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
,
 
1
6
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
s
t
o
r
e
_
f
3
2
(
a
c
t
u
a
l
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
e
c
t
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
{
}
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
p
u
t
[
"
n
a
m
e
"
]
.
a
s
_
s
t
r
(
)
.
u
n
w
r
a
p
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
d
i
t
i
o
n
s
,
 
1
4
4
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
e
t
a
i
l
_
s
q
r
t
_
a
p
p
r
o
x
_
u
s
e
s
_
t
h
e
_
q
u
a
n
t
i
z
e
d
_
m
a
n
t
i
s
s
a
_
t
a
b
l
e
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
t
w
o
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
i
3
2
(
2
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
q
r
t
_
a
p
p
r
o
x
_
f
3
2
(
t
w
o
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
0
x
3
f
b
5
_
0
4
f
3
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
o
w
e
r
_
h
a
l
f
_
l
a
s
t
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
f
f
f
_
f
c
0
0
)
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
q
r
t
_
a
p
p
r
o
x
_
f
3
2
(
l
o
w
e
r
_
h
a
l
f
_
l
a
s
t
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
3
f
b
5
_
0
3
8
9
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
u
p
p
e
r
_
h
a
l
f
_
l
a
s
t
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
0
x
4
0
7
f
_
f
c
0
0
)
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
q
r
t
_
a
p
p
r
o
x
_
f
3
2
(
u
p
p
e
r
_
h
a
l
f
_
l
a
s
t
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
3
f
f
f
_
f
d
f
f
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
v
a
l
u
e
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
i
3
2
(
1
_
2
3
4
_
5
6
7
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
p
p
r
o
x
i
m
a
t
e
 
=
 
s
q
r
t
_
a
p
p
r
o
x
_
f
3
2
(
v
a
l
u
e
)
.
u
n
w
r
a
p
(
)
.
b
i
t
s
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
n
e
!
(
a
p
p
r
o
x
i
m
a
t
e
,
 
(
1
_
2
3
4
_
5
6
7
.
0
f
3
2
.
s
q
r
t
(
)
)
.
t
o
_
b
i
t
s
(
)
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
_
m
a
t
c
h
e
s
_
r
e
t
a
i
l
_
f
i
x
t
u
r
e
s
_
a
n
d
_
s
i
g
n
e
d
_
e
d
g
e
s
(
)
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
S
T
A
N
D
A
R
D
_
A
D
J
U
S
T
_
F
O
R
_
Z
_
M
U
L
T
I
P
L
I
E
R
.
b
i
t
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
x
3
f
c
2
_
5
e
5
3
_
7
4
3
4
_
4
9
6
0
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
0
)
,
 
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
1
0
4
)
,
 
1
5
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
2
0
8
)
,
 
3
0
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
2
5
6
)
,
 
3
7
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
7
2
7
)
,
 
1
0
4
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
7
2
8
)
,
 
1
0
5
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
1
_
5
0
0
)
,
 
2
1
6
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
-
1
0
4
)
,
 
-
1
4
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
-
4
0
0
)
,
 
-
5
6
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
_
t
a
b
l
e
_
m
a
t
c
h
e
s
_
t
h
e
_
e
v
a
l
u
a
t
i
o
n
_
a
t
_
i
t
s
_
e
d
g
e
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
a
s
t
 
=
 
A
D
J
U
S
T
_
F
O
R
_
Z
_
T
A
B
L
E
_
L
E
N
 
a
s
 
i
3
2
 
-
 
1
;
 
 
 
 
 
 
 
 
f
o
r
 
z
 
i
n
 
[
0
,
 
7
2
7
,
 
7
2
8
,
 
l
a
s
t
,
 
l
a
s
t
 
+
 
1
,
 
-
1
]
 
{
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
(
z
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
_
e
v
a
l
u
a
t
e
d
(
z
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
Z
 
{
z
}
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}

    /// The integer root and the x87-stored root agree bit for bit, at the
    /// binary32 chopping boundary and around it.
    #[test]
    fn an_integer_square_root_matches_the_x87_stored_root() {
        for squares in [
            0,
            1,
            2,
            3,
            15,
            16,
            17,
            255,
            256,
            1_000_000,
            16_777_215,
            16_777_216,
            16_777_217,
            1 << 30,
            i32::MAX,
            i32::MIN,
            -1,
            -3,
            -16_777_217,
        ] {
            let expected = sqrt_approx_f32(X87Chop53::load_i32(squares))
                .expect("finite")
                .bits();
            assert_eq!(sqrt_approx_square_bits(squares), expected, "{squares}");
        }
    }

    /// The integer root and the x87-stored root agree bit for bit over the
    /// whole range a search can ask of, not only at the listed boundaries.
    ///
    /// A search asks of a squared distance up to `i32::MAX`, and the store
    /// chops at 24 significant bits, so every power of two and its
    /// neighbours are the places where the two paths could part.
    #[test]
    fn the_integer_root_matches_the_x87_stored_root_over_its_range() {
        for exponent in 0..31 {
            let power = 1_i32 << exponent;
            for squares in [power - 1, power, power + 1, power + (power >> 1)] {
                let expected = sqrt_approx_f32(X87Chop53::load_i32(squares))
                    .expect("finite")
                    .bits();
                assert_eq!(sqrt_approx_square_bits(squares), expected, "{squares}");
            }
        }
        // A strided sweep over the whole range a search can ask of, including
        // the values a 16-bit coordinate difference produces.
        for squares in (0..=i32::MAX).step_by(65_537) {
            let expected = sqrt_approx_f32(X87Chop53::load_i32(squares))
                .expect("finite")
                .bits();
            assert_eq!(sqrt_approx_square_bits(squares), expected, "{squares}");
        }
    }

    /// The memoized mantissa table is the computed table, entry for entry.
    #[test]
    fn the_memoized_mantissa_table_is_the_computed_one() {
        let table = sqrt_approx_table();
        assert_eq!(table.len(), SQRT_TABLE_LEN);
        for (index, entry) in table.iter().enumerate() {
            assert_eq!(
                *entry,
                sqrt_approx_table_entry(index as u32),
                "entry {index}"
            );
        }
    }
}