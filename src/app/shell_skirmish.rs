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
u
s
e
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
h
e
l
l
_
l
a
y
o
u
t
:
:
{
c
h
o
o
s
e
_
m
a
p
_
l
a
y
o
u
t
,
 
s
k
i
r
m
i
s
h
_
l
a
y
o
u
t
}
;
u
s
e
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
h
e
l
l
_
t
r
a
n
s
i
t
i
o
n
:
:
S
h
e
l
l
S
l
i
d
e
K
i
n
d
;
u
s
e
 
c
r
a
t
e
:
:
a
p
p
:
:
s
h
e
l
l
_
r
o
u
t
e
:
:
S
h
e
l
l
R
o
u
t
e
;
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
p
a
g
e
:
:
P
a
g
e
C
u
e
;
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
P
o
i
n
t
e
r
;
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
{
 
 
 
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
B
u
t
t
o
n
,
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
S
t
a
t
e
,
 
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
K
i
n
d
,
 
C
h
o
o
s
e
M
a
p
S
e
l
e
c
t
i
o
n
,
 
 
 
 
S
k
i
r
m
i
s
h
S
h
e
l
l
A
c
t
i
o
n
,
 
S
k
i
r
m
i
s
h
S
h
e
l
l
D
i
a
l
o
g
,
}
;
/
/
/
 
S
k
i
r
m
i
s
h
'
s
 
v
a
l
i
d
a
t
i
o
n
 
b
o
x
 
(
`
0
x
C
E
`
)
.
c
o
n
s
t
 
V
A
L
I
D
A
T
I
O
N
_
B
O
X
:
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
d
e
s
c
r
i
p
t
o
r
:
:
D
i
a
l
o
g
R
e
s
o
u
r
c
e
I
d
 
=
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
d
e
s
c
r
i
p
t
o
r
:
:
D
i
a
l
o
g
R
e
s
o
u
r
c
e
I
d
(
0
x
0
0
C
E
)
;
/
/
/
 
T
h
e
 
o
p
e
n
 
C
h
o
o
s
e
 
M
a
p
 
d
i
a
l
o
g
.
f
n
 
c
h
o
o
s
e
r
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
O
p
t
i
o
n
<
&
m
u
t
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
S
t
a
t
e
>
 
{
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
 
 
 
 
 
 
 
 
.
a
s
_
m
u
t
(
)
}
i
m
p
l
 
A
p
p
 
{
 
 
 
 
/
/
/
 
V
E
R
A
'
s
 
T
e
a
m
 
S
t
a
r
t
s
 
i
n
 
t
h
e
 
g
a
m
e
 
r
o
o
m
:
 
t
h
e
 
s
t
a
r
t
 
c
e
l
l
s
 
 
 
 
/
/
/
 
o
f
 
s
h
e
l
l
 
m
a
p
 
`
m
a
p
`
 
b
y
 
s
t
a
r
t
 
i
n
d
e
x
.
 
A
 
m
a
p
 
g
i
v
e
s
 
i
t
s
 
s
t
a
r
t
 
w
a
y
p
o
i
n
t
s
;
 
 
 
 
/
/
/
 
t
h
e
 
r
a
n
d
o
m
 
m
a
p
 
g
i
v
e
s
 
t
h
e
 
s
t
a
r
t
s
 
o
f
 
t
h
e
 
l
a
s
t
 
G
e
n
e
r
a
t
e
 
 
 
 
/
/
/
 
(
`
0
x
0
0
5
8
B
8
2
0
`
'
s
 
h
e
a
d
e
r
)
,
 
n
o
n
e
 
b
e
f
o
r
e
 
o
n
e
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
 
m
a
p
_
s
t
a
r
t
_
c
e
l
l
s
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
m
a
p
:
 
u
s
i
z
e
)
 
-
>
 
V
e
c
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
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
e
n
t
r
y
)
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
.
g
e
t
(
m
a
p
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
 
V
e
c
:
:
n
e
w
(
)
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
i
f
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
r
e
n
d
e
r
:
:
i
s
_
r
a
n
d
o
m
_
m
a
p
_
s
e
n
t
i
n
e
l
_
e
n
t
r
y
(
e
n
t
r
y
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
h
e
a
d
e
r
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
r
a
n
d
o
m
_
m
a
p
_
r
e
t
e
n
t
i
o
n
.
g
e
n
e
r
a
t
e
d
_
h
e
a
d
e
r
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
u
n
t
 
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
h
e
a
d
e
r
.
c
o
u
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
_
o
r
(
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
h
e
a
d
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
e
l
l
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
a
k
e
(
c
o
u
n
t
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
&
(
x
,
 
y
)
|
 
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
x
)
,
 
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
y
)
)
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
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
S
t
a
r
t
 
c
o
l
u
m
n
 
n
a
m
e
s
 
a
 
s
t
a
r
t
 
b
y
 
w
a
y
p
o
i
n
t
 
i
n
d
e
x
,
 
s
o
 
o
n
l
y
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
l
e
a
d
i
n
g
 
u
n
b
r
o
k
e
n
 
r
u
n
 
0
,
 
1
,
 
2
.
.
.
 
c
a
n
 
b
e
 
g
i
v
e
n
 
o
u
t
 
b
y
 
p
o
s
i
t
i
o
n
.
 
 
 
 
 
 
 
 
e
n
t
r
y
 
 
 
 
 
 
 
 
 
 
 
 
.
m
u
l
t
i
p
l
a
y
e
r
_
s
t
a
r
t
_
w
a
y
p
o
i
n
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
u
m
e
r
a
t
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
t
a
k
e
_
w
h
i
l
e
(
|
(
p
o
s
i
t
i
o
n
,
 
w
a
y
p
o
i
n
t
)
|
 
w
a
y
p
o
i
n
t
.
i
n
d
e
x
 
a
s
 
u
s
i
z
e
 
=
=
 
*
p
o
s
i
t
i
o
n
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
(
_
,
 
w
a
y
p
o
i
n
t
)
|
 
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
a
y
p
o
i
n
t
.
r
x
)
,
 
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
a
y
p
o
i
n
t
.
r
y
)
)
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
 
 
 
 
/
/
/
 
V
E
R
A
'
s
 
T
e
a
m
 
S
t
a
r
t
s
:
 
h
o
w
 
f
a
r
 
a
 
g
r
o
u
n
d
 
u
n
i
t
 
d
r
i
v
e
s
 
b
e
t
w
e
e
n
 
s
h
e
l
l
 
m
a
p
 
 
 
 
/
/
/
 
`
m
a
p
`
'
s
 
`
s
t
a
r
t
s
`
,
 
b
y
 
s
t
a
r
t
 
i
n
d
e
x
,
 
o
r
 
`
N
o
n
e
`
 
w
h
e
r
e
 
t
h
e
 
r
o
o
m
 
c
a
n
n
o
t
 
r
e
a
d
 
 
 
 
/
/
/
 
t
h
e
 
m
a
p
'
s
 
t
e
r
r
a
i
n
 
(
t
h
e
 
r
a
n
d
o
m
 
m
a
p
,
 
o
r
 
n
o
 
r
e
s
i
d
e
n
t
 
a
s
s
e
t
s
 
o
r
 
R
u
l
e
s
)
 
a
n
d
 
 
 
 
/
/
/
 
T
e
a
m
 
S
t
a
r
t
s
 
m
e
a
s
u
r
e
s
 
s
t
r
a
i
g
h
t
 
l
i
n
e
s
.
 
E
a
c
h
 
c
a
l
l
 
r
e
a
d
s
 
t
h
e
 
m
a
p
 
f
i
l
e
 
a
n
d
 
 
 
 
/
/
/
 
i
t
s
 
t
h
e
a
t
e
r
,
 
w
h
i
c
h
 
m
a
k
e
s
 
t
h
a
t
 
t
h
e
a
t
e
r
'
s
 
a
r
c
h
i
v
e
s
 
t
h
e
 
a
c
t
i
v
e
 
o
n
e
s
 
u
n
t
i
l
 
 
 
 
/
/
/
 
a
 
G
e
n
e
r
a
t
e
 
o
r
 
a
 
m
a
t
c
h
 
l
o
a
d
 
p
i
c
k
s
 
i
t
s
 
o
w
n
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
 
m
a
p
_
d
r
i
v
e
_
d
i
s
t
a
n
c
e
s
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
m
a
p
:
 
u
s
i
z
e
,
 
 
 
 
 
 
 
 
s
t
a
r
t
s
:
 
&
[
(
i
3
2
,
 
i
3
2
)
]
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
V
e
c
<
V
e
c
<
O
p
t
i
o
n
<
u
3
2
>
>
>
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
e
n
t
r
y
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
.
g
e
t
(
m
a
p
)
?
;
 
 
 
 
 
 
 
 
i
f
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
r
e
n
d
e
r
:
:
i
s
_
r
a
n
d
o
m
_
m
a
p
_
s
e
n
t
i
n
e
l
_
e
n
t
r
y
(
e
n
t
r
y
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
f
i
l
e
_
n
a
m
e
 
=
 
e
n
t
r
y
.
f
i
l
e
_
n
a
m
e
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
e
l
l
s
 
=
 
s
t
a
r
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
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
|
&
(
x
,
 
y
)
|
 
S
o
m
e
(
(
u
1
6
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
x
)
.
o
k
(
)
?
,
 
u
1
6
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
y
)
.
o
k
(
)
?
)
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
:
:
<
O
p
t
i
o
n
<
V
e
c
<
_
>
>
>
(
)
?
;
 
 
 
 
 
 
 
 
l
e
t
 
r
a
2
_
d
i
r
 
=
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
g
a
m
e
_
c
o
n
f
i
g
.
a
s
_
r
e
f
(
)
?
.
p
a
t
h
s
.
r
a
2
_
d
i
r
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
a
s
s
e
t
s
,
 
r
u
l
e
s
,
 
_
)
 
=
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
m
a
n
a
g
e
r
_
a
n
d
_
r
u
l
e
s
_
w
i
t
h
_
t
i
l
e
_
c
a
c
h
e
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
a
s
s
e
t
s
,
 
r
u
l
e
s
)
 
=
 
(
a
s
s
e
t
s
?
,
 
r
u
l
e
s
?
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
p
 
=
 
m
a
t
c
h
 
c
r
a
t
e
:
:
m
a
p
:
:
s
o
u
r
c
e
:
:
l
o
a
d
_
m
a
p
_
b
y
_
n
a
m
e
_
o
r
_
p
a
t
h
_
w
i
t
h
_
a
s
s
e
t
s
(
 
 
 
 
 
 
 
 
 
 
 
 
&
r
a
2
_
d
i
r
,
 
&
f
i
l
e
_
n
a
m
e
,
 
a
s
s
e
t
s
,
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
l
o
a
d
e
d
)
 
=
>
 
l
o
a
d
e
d
.
m
a
p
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
"
T
e
a
m
 
S
t
a
r
t
s
 
m
e
a
s
u
r
e
s
 
s
t
r
a
i
g
h
t
 
l
i
n
e
s
:
 
m
a
p
 
{
f
i
l
e
_
n
a
m
e
}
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
t
h
e
a
t
e
r
)
 
=
 
c
r
a
t
e
:
:
m
a
p
:
:
t
h
e
a
t
e
r
:
:
l
o
a
d
_
t
h
e
a
t
e
r
(
a
s
s
e
t
s
,
 
&
m
a
p
.
h
e
a
d
e
r
.
t
h
e
a
t
e
r
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
T
e
a
m
 
S
t
a
r
t
s
 
m
e
a
s
u
r
e
s
 
s
t
r
a
i
g
h
t
 
l
i
n
e
s
:
 
t
h
e
a
t
e
r
 
{
}
 
u
n
a
v
a
i
l
a
b
l
e
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
a
p
.
h
e
a
d
e
r
.
t
h
e
a
t
e
r
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
S
o
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
p
a
t
h
f
i
n
d
i
n
g
:
:
d
r
i
v
e
_
d
i
s
t
a
n
c
e
:
:
m
a
p
_
d
r
i
v
e
_
d
i
s
t
a
n
c
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
a
p
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
t
h
e
a
t
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
s
e
l
e
c
t
e
d
_
r
u
l
e
s
_
r
o
o
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
f
i
x
e
d
_
a
r
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
c
e
l
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
C
h
o
o
s
e
 
M
a
p
 
s
e
a
r
c
h
 
l
i
n
e
 
t
a
k
e
s
 
k
e
y
s
 
o
n
l
y
 
w
h
i
l
e
 
i
t
s
 
p
a
g
e
 
i
s
 
a
c
t
i
v
e
.
 
 
 
 
/
/
/
 
I
t
s
 
v
i
s
i
b
l
e
 
r
e
c
t
a
n
g
l
e
 
a
l
s
o
 
a
n
c
h
o
r
s
 
t
h
e
 
p
l
a
t
f
o
r
m
'
s
 
I
M
E
 
c
a
n
d
i
d
a
t
e
 
U
I
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
i
m
e
_
r
e
c
t
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
g
e
o
m
:
:
R
e
c
t
P
x
>
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
a
p
p
:
:
i
n
p
u
t
:
:
p
r
e
c
e
d
e
n
c
e
:
:
{
I
n
p
u
t
L
a
y
e
r
,
 
S
c
r
e
e
n
P
a
g
e
}
;
 
 
 
 
 
 
 
 
i
f
 
!
m
a
t
c
h
e
s
!
(
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
i
n
p
u
t
:
:
p
r
e
c
e
d
e
n
c
e
:
:
i
n
p
u
t
_
l
a
y
e
r
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
I
n
p
u
t
L
a
y
e
r
:
:
S
c
r
e
e
n
(
S
c
r
e
e
n
P
a
g
e
:
:
N
e
t
w
o
r
k
S
e
t
u
p
 
|
 
S
c
r
e
e
n
P
a
g
e
:
:
S
k
i
r
m
i
s
h
)
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
o
d
a
l
 
=
 
(
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
)
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
m
o
d
a
l
|
 
m
o
d
a
l
.
m
e
s
s
a
g
e
_
b
o
x
.
i
s
_
n
o
n
e
(
)
 
&
&
 
!
m
o
d
a
l
.
i
s
_
h
i
d
d
e
n
(
)
)
?
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
c
h
o
o
s
e
_
m
a
p
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
S
o
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
r
e
n
d
e
r
:
:
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
i
m
e
_
a
r
e
a
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
y
o
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
o
d
a
l
.
s
e
a
r
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
p
p
l
y
 
c
o
m
m
i
t
t
e
d
 
i
n
p
u
t
-
m
e
t
h
o
d
 
t
e
x
t
 
t
o
 
C
h
o
o
s
e
 
M
a
p
'
s
 
s
e
a
r
c
h
 
l
i
n
e
,
 
a
s
 
 
 
 
/
/
/
 
t
h
e
 
o
r
d
i
n
a
r
y
 
k
e
y
 
p
a
t
h
 
d
o
e
s
;
 
i
t
s
 
c
o
n
t
r
o
l
 
c
h
a
r
a
c
t
e
r
s
 
a
r
e
 
d
r
o
p
p
e
d
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
t
e
x
t
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
t
e
x
t
:
 
&
s
t
r
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
t
e
x
t
 
=
 
t
e
x
t
.
c
h
a
r
s
(
)
.
f
i
l
t
e
r
(
|
c
h
|
 
!
c
h
.
i
s
_
c
o
n
t
r
o
l
(
)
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
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
i
n
p
u
t
(
s
t
a
t
e
,
 
v
e
r
a
2
0
k
_
g
u
i
:
:
I
n
p
u
t
E
v
e
n
t
:
:
T
e
x
t
(
t
e
x
t
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
y
p
e
d
 
t
e
x
t
 
o
r
 
B
a
c
k
s
p
a
c
e
 
f
o
r
 
t
h
e
 
s
e
a
r
c
h
 
l
i
n
e
 
o
f
 
a
 
C
h
o
o
s
e
 
M
a
p
 
t
h
a
t
 
 
 
 
/
/
/
 
t
a
k
e
s
 
k
e
y
s
 
(
s
e
e
 
[
`
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
i
m
e
_
r
e
c
t
`
]
)
,
 
t
h
r
o
u
g
h
 
i
t
s
 
 
 
 
/
/
/
 
e
d
i
t
;
 
f
a
l
s
e
 
w
h
e
n
 
n
o
n
e
 
d
o
e
s
.
 
 
 
 
f
n
 
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
i
n
p
u
t
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
e
v
e
n
t
:
 
v
e
r
a
2
0
k
_
g
u
i
:
:
I
n
p
u
t
E
v
e
n
t
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
i
m
e
_
r
e
c
t
(
s
t
a
t
e
)
.
i
s
_
n
o
n
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
c
h
o
o
s
e
_
m
a
p
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
.
a
s
_
m
u
t
(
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
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
c
h
o
o
s
e
_
m
a
p
_
p
a
g
e
:
:
s
e
a
r
c
h
_
i
n
p
u
t
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
y
o
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
r
e
c
o
r
d
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
p
a
g
e
 
s
e
l
e
c
t
e
d
 
a
n
o
t
h
e
r
 
m
a
p
:
 
t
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
 
r
e
t
e
n
t
i
o
n
 
f
o
l
l
o
w
s
 
i
t
 
 
 
 
/
/
/
 
a
n
d
 
t
h
e
 
p
r
e
v
i
e
w
 
i
s
 
d
r
a
w
n
 
a
g
a
i
n
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
n
o
t
e
_
s
e
l
e
c
t
e
d
_
s
h
e
l
l
_
m
a
p
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
f
i
l
e
_
n
a
m
e
:
 
&
s
t
r
)
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
r
a
n
d
o
m
_
m
a
p
_
r
e
t
e
n
t
i
o
n
.
s
e
l
e
c
t
_
m
a
p
(
f
i
l
e
_
n
a
m
e
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
p
r
e
v
i
e
w
_
t
e
x
t
u
r
e
 
=
 
N
o
n
e
;
 
 
 
 
}
 
 
 
 
/
/
/
 
S
k
i
r
m
i
s
h
 
B
a
c
k
 
(
`
0
x
5
C
0
`
)
:
 
t
h
e
 
p
r
o
c
 
p
a
c
k
s
 
t
h
e
 
s
e
s
s
i
o
n
 
l
i
k
e
 
S
t
a
r
t
 
d
o
e
s
 
 
 
 
/
/
/
 
(
`
0
x
0
0
6
A
C
E
E
0
`
)
,
 
t
h
e
n
 
t
h
e
 
r
u
n
n
e
r
 
t
e
a
r
s
 
t
h
e
 
d
i
a
l
o
g
 
d
o
w
n
:
 
t
h
e
 
t
e
a
r
d
o
w
n
 
 
 
 
/
/
/
 
s
l
i
d
e
 
b
a
c
k
 
t
o
 
t
h
e
 
S
i
n
g
l
e
 
P
l
a
y
e
r
 
p
a
g
e
 
`
0
x
1
0
0
`
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
b
a
c
k
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
n
o
t
e
_
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
m
a
t
c
h
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
c
k
_
l
a
u
n
c
h
_
s
e
s
s
i
o
n
_
w
i
t
h
o
u
t
_
s
t
a
r
t
_
v
a
l
i
d
a
t
i
o
n
(
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
,
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
r
a
w
_
s
e
s
s
i
o
n
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
E
r
r
(
e
r
r
)
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
u
l
t
i
p
l
a
y
e
r
_
s
h
e
l
l
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
l
o
s
e
_
s
h
e
l
l
_
t
r
a
n
s
a
c
t
i
o
n
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
a
w
_
s
e
s
s
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
I
n
v
a
l
i
d
 
C
o
o
p
e
r
a
t
i
v
e
 
c
o
n
t
e
n
t
 
h
a
s
 
n
o
 
p
a
r
i
t
y
-
s
a
f
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
t
r
y
 
c
a
p
.
 
K
e
e
p
 
B
a
c
k
 
u
s
a
b
l
e
,
 
s
u
r
f
a
c
e
 
t
h
e
 
m
a
l
f
o
r
m
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
a
t
a
,
 
a
n
d
 
r
e
t
a
i
n
 
e
v
e
r
y
 
d
r
a
w
 
c
o
n
s
u
m
e
d
 
b
e
f
o
r
e
 
e
r
r
o
r
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
C
o
u
l
d
 
n
o
t
 
c
o
m
p
l
e
t
e
 
C
o
o
p
e
r
a
t
i
v
e
 
B
a
c
k
 
r
a
n
d
o
m
i
z
a
t
i
o
n
:
 
{
e
r
r
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
"
C
o
u
l
d
 
n
o
t
 
p
a
c
k
 
r
a
w
 
S
k
i
r
m
i
s
h
 
B
a
c
k
 
s
e
s
s
i
o
n
:
 
{
e
r
r
:
?
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
e
a
v
e
_
s
h
e
l
l
_
d
i
a
l
o
g
(
s
t
a
t
e
,
 
S
h
e
l
l
S
l
i
d
e
K
i
n
d
:
:
S
k
i
r
m
i
s
h
,
 
A
p
p
:
:
c
o
m
m
i
t
_
s
k
i
r
m
i
s
h
_
b
a
c
k
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
S
k
i
r
m
i
s
h
 
S
t
a
r
t
 
a
f
t
e
r
 
t
h
e
 
t
e
a
r
d
o
w
n
 
s
l
i
d
e
:
 
`
0
x
0
0
6
A
E
2
C
0
`
 
d
e
s
t
r
o
y
s
 
t
h
e
 
 
 
 
/
/
/
 
d
i
a
l
o
g
,
 
w
r
i
t
e
s
 
t
h
e
 
s
e
s
s
i
o
n
 
f
i
e
l
d
s
 
(
`
0
x
0
0
6
9
9
0
A
0
`
)
 
a
n
d
 
r
e
t
u
r
n
s
 
t
r
u
e
,
 
a
n
d
 
 
 
 
/
/
/
 
M
a
i
n
_
G
a
m
e
 
l
a
u
n
c
h
e
s
 
t
h
e
 
s
c
e
n
a
r
i
o
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
o
m
m
i
t
_
s
k
i
r
m
i
s
h
_
s
t
a
r
t
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
:
 
c
r
a
t
e
:
:
s
k
i
r
m
i
s
h
_
l
a
u
n
c
h
:
:
S
k
i
r
m
i
s
h
L
a
u
n
c
h
S
e
s
s
i
o
n
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
t
e
a
r
d
o
w
n
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
m
u
l
t
i
p
l
a
y
e
r
_
s
h
e
l
l
_
r
u
n
t
i
m
e
.
p
e
r
s
i
s
t
_
s
n
a
p
s
h
o
t
(
)
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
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
 
S
e
l
f
:
:
s
t
a
r
t
_
s
k
i
r
m
i
s
h
_
s
e
s
s
i
o
n
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
t
c
h
_
b
o
o
t
s
t
r
a
p
:
:
O
r
d
i
n
a
r
y
M
a
t
c
h
S
e
e
d
C
l
o
c
k
,
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
C
a
n
n
o
t
 
s
t
a
r
t
 
s
k
i
r
m
i
s
h
:
 
{
e
r
r
o
r
:
#
}
"
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
S
k
i
r
m
i
s
h
 
B
a
c
k
 
a
f
t
e
r
 
t
h
e
 
t
e
a
r
d
o
w
n
 
s
l
i
d
e
:
 
t
h
e
 
s
e
s
s
i
o
n
 
f
i
e
l
d
s
 
a
r
e
 
w
r
i
t
t
e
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
6
9
9
0
A
0
`
)
,
 
t
h
e
n
 
s
t
a
t
e
 
1
 
b
u
i
l
d
s
 
t
h
e
 
S
i
n
g
l
e
 
P
l
a
y
e
r
 
p
a
g
e
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
o
m
m
i
t
_
s
k
i
r
m
i
s
h
_
b
a
c
k
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
m
u
l
t
i
p
l
a
y
e
r
_
s
h
e
l
l
_
r
u
n
t
i
m
e
.
p
e
r
s
i
s
t
_
s
n
a
p
s
h
o
t
(
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
t
e
a
r
d
o
w
n
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
o
p
e
n
_
s
i
n
g
l
e
_
p
l
a
y
e
r
_
s
h
e
l
l
(
s
t
a
t
e
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
`
0
x
1
0
2
`
 
c
l
o
s
e
s
:
 
i
t
s
 
b
o
x
e
s
 
a
n
d
 
t
h
e
 
n
a
m
e
 
e
d
i
t
'
s
 
f
o
c
u
s
 
g
o
 
w
i
t
h
 
i
t
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
t
e
a
r
d
o
w
n
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
r
o
u
t
e
 
=
 
S
h
e
l
l
R
o
u
t
e
:
:
M
a
i
n
M
e
n
u
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
f
i
r
s
t
_
p
a
i
n
t
_
s
l
i
d
e
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
g
a
m
e
_
o
p
t
i
o
n
s
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
b
l
u
r
_
p
l
a
y
e
r
_
n
a
m
e
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
p
r
e
v
i
e
w
_
t
e
x
t
u
r
e
 
=
 
N
o
n
e
;
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
s
t
a
r
t
_
s
k
i
r
m
i
s
h
_
s
e
s
s
i
o
n
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
:
 
c
r
a
t
e
:
:
s
k
i
r
m
i
s
h
_
l
a
u
n
c
h
:
:
S
k
i
r
m
i
s
h
L
a
u
n
c
h
S
e
s
s
i
o
n
,
 
 
 
 
 
 
 
 
c
l
o
c
k
:
 
&
m
u
t
 
i
m
p
l
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
t
c
h
_
b
o
o
t
s
t
r
a
p
:
:
M
a
t
c
h
S
e
e
d
C
l
o
c
k
,
 
 
 
 
)
 
-
>
 
a
n
y
h
o
w
:
:
R
e
s
u
l
t
<
(
)
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
a
c
c
e
p
t
e
d
_
r
a
n
d
o
m
_
m
a
p
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
r
a
n
d
o
m
_
m
a
p
_
r
e
t
e
n
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
t
a
k
e
_
a
c
c
e
p
t
a
n
c
e
_
f
o
r
_
l
o
a
d
i
n
g
(
s
e
s
s
i
o
n
.
s
e
l
e
c
t
e
d
_
m
a
p
_
f
i
l
e
.
a
s
_
d
e
r
e
f
(
)
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
r
e
m
a
t
c
h
 
o
f
 
t
h
e
 
s
a
m
e
 
r
a
n
d
o
m
 
m
a
p
:
 
t
h
e
 
f
i
r
s
t
 
l
a
u
n
c
h
 
c
o
n
s
u
m
e
d
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
a
c
c
e
p
t
e
d
 
s
e
t
u
p
,
 
s
o
 
t
h
e
 
s
h
e
l
l
'
s
 
r
e
t
a
i
n
e
d
 
s
t
a
g
i
n
g
 
s
u
p
p
l
i
e
s
 
t
h
e
 
s
t
a
r
t
s
.
 
 
 
 
 
 
 
 
l
e
t
 
r
e
m
a
t
c
h
_
s
t
a
g
i
n
g
 
=
 
a
c
c
e
p
t
e
d
_
r
a
n
d
o
m
_
m
a
p
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
t
h
e
n
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
s
h
e
l
l
_
r
a
n
d
o
m
_
m
a
p
:
:
A
c
c
e
p
t
e
d
R
m
g
S
t
a
r
t
S
t
a
g
i
n
g
:
:
f
r
o
m
_
r
e
t
a
i
n
e
d
_
s
t
a
g
i
n
g
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
m
u
l
t
i
p
l
a
y
e
r
_
s
h
e
l
l
_
r
u
n
t
i
m
e
.
s
t
a
r
t
_
s
t
a
g
i
n
g
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
.
s
e
l
e
c
t
e
d
_
m
a
p
_
f
i
l
e
.
a
s
_
d
e
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
.
f
l
a
t
t
e
n
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
q
u
e
s
t
 
=
 
m
a
t
c
h
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
t
c
h
_
b
o
o
t
s
t
r
a
p
:
:
c
l
a
s
s
i
f
y
_
s
t
a
r
t
u
p
_
s
e
s
s
i
o
n
(
&
s
e
s
s
i
o
n
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
t
c
h
_
b
o
o
t
s
t
r
a
p
:
:
S
t
a
r
t
u
p
S
e
s
s
i
o
n
C
l
a
s
s
i
f
i
c
a
t
i
o
n
:
:
A
c
c
e
p
t
e
d
E
x
p
l
i
c
i
t
F
i
x
e
d
B
a
t
t
l
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
c
c
e
p
t
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
r
r
e
l
a
t
i
o
n
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
t
c
h
_
b
o
o
t
s
t
r
a
p
:
:
a
l
l
o
c
a
t
e
_
m
a
t
c
h
_
c
o
r
r
e
l
a
t
i
o
n
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
n
e
x
t
_
m
a
t
c
h
_
c
o
r
r
e
l
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
?
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
t
a
r
t
u
p
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
t
c
h
_
b
o
o
t
s
t
r
a
p
:
:
p
r
e
p
a
r
e
_
m
a
t
c
h
_
s
t
a
r
t
u
p
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
r
r
e
l
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
*
a
c
c
e
p
t
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
c
k
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
l
o
a
d
i
n
g
:
:
p
u
m
p
:
:
L
o
a
d
i
n
g
R
e
q
u
e
s
t
:
:
a
c
c
e
p
t
e
d
_
s
k
i
r
m
i
s
h
(
s
t
a
r
t
u
p
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
t
c
h
_
b
o
o
t
s
t
r
a
p
:
:
S
t
a
r
t
u
p
S
e
s
s
i
o
n
C
l
a
s
s
i
f
i
c
a
t
i
o
n
:
:
U
n
v
e
r
i
f
i
e
d
L
e
g
a
c
y
(
r
e
a
s
o
n
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
"
S
k
i
r
m
i
s
h
 
s
t
a
r
t
u
p
 
u
s
e
s
 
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
 
c
o
m
p
a
t
i
b
i
l
i
t
y
 
p
a
t
h
:
 
{
r
e
a
s
o
n
:
?
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
e
d
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
t
c
h
_
b
o
o
t
s
t
r
a
p
:
:
r
e
a
d
_
m
a
t
c
h
_
s
e
e
d
(
c
l
o
c
k
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
l
o
a
d
i
n
g
:
:
p
u
m
p
:
:
L
o
a
d
i
n
g
R
e
q
u
e
s
t
:
:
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
l
e
g
a
c
y
_
s
k
i
r
m
i
s
h
(
s
e
s
s
i
o
n
,
 
s
e
e
d
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
.
w
i
t
h
_
a
c
c
e
p
t
e
d
_
r
a
n
d
o
m
_
m
a
p
(
a
c
c
e
p
t
e
d
_
r
a
n
d
o
m
_
m
a
p
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
s
t
a
r
t
_
s
t
a
g
i
n
g
(
r
e
m
a
t
c
h
_
s
t
a
g
i
n
g
)
;
 
 
 
 
 
 
 
 
/
/
 
G
a
m
e
M
o
d
e
 
s
t
a
y
s
 
5
 
t
h
r
o
u
g
h
 
t
h
e
 
g
a
m
e
,
 
s
o
 
t
h
e
 
s
h
e
l
l
 
r
e
s
u
m
e
s
 
o
n
 
a
 
n
e
w
 
 
 
 
 
 
 
 
/
/
 
`
0
x
1
0
2
`
 
a
f
t
e
r
w
a
r
d
s
 
(
`
A
p
p
:
:
r
e
s
u
m
e
_
s
h
e
l
l
_
a
f
t
e
r
_
m
a
t
c
h
`
)
.
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
r
o
u
t
e
 
=
 
S
h
e
l
l
R
o
u
t
e
:
:
S
k
i
r
m
i
s
h
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
f
i
r
s
t
_
p
a
i
n
t
_
s
l
i
d
e
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
p
r
e
v
i
e
w
_
t
e
x
t
u
r
e
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
l
o
a
d
i
n
g
:
:
p
u
m
p
:
:
b
e
g
i
n
_
l
o
a
d
i
n
g
(
s
t
a
t
e
,
 
r
e
q
u
e
s
t
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
z
o
o
m
_
l
e
v
e
l
 
=
 
1
.
0
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
z
o
o
m
_
t
a
r
g
e
t
 
=
 
1
.
0
;
 
 
 
 
 
 
 
 
O
k
(
(
)
)
 
 
 
 
}
 
 
 
 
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
 
e
n
s
u
r
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
c
h
r
o
m
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
y
r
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
s
t
y
l
e
 
=
 
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
.
p
l
a
y
s
_
y
r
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
s
t
y
l
e
(
)
;
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
c
h
r
o
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
_
a
n
d
(
|
a
t
l
a
s
|
 
a
t
l
a
s
.
y
r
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
s
t
y
l
e
 
=
=
 
y
r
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
s
t
y
l
e
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
t
r
u
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
D
r
o
p
 
a
 
s
t
a
l
e
 
d
e
r
i
v
e
d
 
a
t
l
a
s
 
b
e
f
o
r
e
 
t
r
y
i
n
g
 
t
o
 
b
u
i
l
d
 
t
h
e
 
r
e
q
u
e
s
t
e
d
 
 
 
 
 
 
 
 
/
/
 
s
t
y
l
e
.
 
A
 
f
a
i
l
e
d
 
r
e
b
u
i
l
d
 
m
u
s
t
 
n
o
t
 
k
e
e
p
 
p
a
i
n
t
i
n
g
 
t
h
e
 
o
l
d
 
p
r
o
f
i
l
e
.
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
c
h
r
o
m
e
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
a
s
s
e
t
s
)
 
=
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
m
a
n
a
g
e
r
(
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
C
o
u
l
d
 
n
o
t
 
p
r
e
p
a
r
e
 
S
k
i
r
m
i
s
h
 
s
h
e
l
l
 
c
h
r
o
m
e
:
 
p
r
o
c
e
s
s
 
a
s
s
e
t
 
m
a
n
a
g
e
r
 
i
s
 
u
n
a
v
a
i
l
a
b
l
e
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
A
r
e
s
'
 
c
o
u
n
t
r
y
 
f
l
a
g
s
 
j
o
i
n
 
t
h
e
 
a
t
l
a
s
 
w
h
e
n
 
A
r
e
s
.
d
l
l
 
i
s
 
l
o
a
d
e
d
 
(
t
h
e
 
 
 
 
 
 
 
 
/
/
 
g
a
m
e
 
i
s
 
r
e
a
d
 
t
h
e
 
A
r
e
s
 
w
a
y
)
.
 
 
 
 
 
 
 
 
l
e
t
 
a
r
e
s
 
=
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
r
e
a
d
s
_
a
r
e
s
_
w
a
y
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
x
t
r
a
_
f
l
a
g
s
 
=
 
i
f
 
a
r
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
t
i
v
e
_
r
u
l
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
u
l
e
s
|
 
r
u
l
e
s
.
c
o
u
n
t
r
y
_
f
l
a
g
_
f
i
l
e
s
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
_
o
r
_
d
e
f
a
u
l
t
(
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
V
e
c
:
:
n
e
w
(
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
d
i
a
l
o
g
_
b
a
c
k
g
r
o
u
n
d
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
d
i
a
l
o
g
_
b
a
c
k
g
r
o
u
n
d
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
t
a
r
t
e
d
 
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
t
i
m
e
:
:
I
n
s
t
a
n
t
:
:
n
o
w
(
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
c
h
r
o
m
e
 
=
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
r
e
n
d
e
r
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
c
h
r
o
m
e
:
:
b
u
i
l
d
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
c
h
r
o
m
e
_
a
t
l
a
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
g
p
u
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
b
a
t
c
h
_
r
e
n
d
e
r
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
y
r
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
s
t
y
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
e
x
t
r
a
_
f
l
a
g
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
i
a
l
o
g
_
b
a
c
k
g
r
o
u
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
(
i
m
a
g
e
,
 
p
a
l
e
t
t
e
)
|
 
(
i
m
a
g
e
.
a
s
_
s
t
r
(
)
,
 
p
a
l
e
t
t
e
.
a
s
_
s
t
r
(
)
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
a
d
y
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
c
h
r
o
m
e
.
i
s
_
s
o
m
e
(
)
;
 
 
 
 
 
 
 
 
i
f
 
r
e
a
d
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
p
a
c
k
 
a
b
o
v
e
 
l
o
g
g
e
d
 
t
h
e
 
a
t
l
a
s
 
s
i
z
e
;
 
t
h
i
s
 
i
s
 
t
h
e
 
w
h
o
l
e
 
b
u
i
l
d
,
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
d
e
c
o
d
i
n
g
 
o
f
 
i
t
s
 
S
H
P
s
 
i
n
c
l
u
d
e
d
.
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
i
n
f
o
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
S
k
i
r
m
i
s
h
 
s
h
e
l
l
 
c
h
r
o
m
e
 
b
u
i
l
t
 
i
n
 
{
:
.
0
}
 
m
s
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
e
d
.
e
l
a
p
s
e
d
(
)
.
a
s
_
s
e
c
s
_
f
6
4
(
)
 
*
 
1
e
3
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
!
r
e
a
d
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
C
o
u
l
d
 
n
o
t
 
p
r
e
p
a
r
e
 
S
k
i
r
m
i
s
h
 
s
h
e
l
l
 
c
h
r
o
m
e
 
f
r
o
m
 
t
h
e
 
r
e
g
i
s
t
e
r
e
d
 
r
e
t
a
i
l
 
a
r
c
h
i
v
e
s
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
r
e
a
d
y
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
a
c
t
i
o
n
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
a
c
t
i
o
n
:
 
S
k
i
r
m
i
s
h
S
h
e
l
l
A
c
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
a
c
t
i
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
k
i
r
m
i
s
h
S
h
e
l
l
A
c
t
i
o
n
:
:
S
t
a
r
t
G
a
m
e
 
=
>
 
S
e
l
f
:
:
s
t
a
r
t
_
g
a
m
e
_
f
r
o
m
_
s
h
e
l
l
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
k
i
r
m
i
s
h
S
h
e
l
l
A
c
t
i
o
n
:
:
B
a
c
k
O
r
E
x
i
t
 
=
>
 
S
e
l
f
:
:
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
b
a
c
k
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
`
0
x
1
0
2
`
 
s
l
i
d
e
s
 
o
u
t
 
(
n
o
t
 
t
o
r
n
 
d
o
w
n
)
 
b
e
f
o
r
e
 
`
0
x
6
B
`
 
r
u
n
s
.
 
 
 
 
 
 
 
 
 
 
 
 
S
k
i
r
m
i
s
h
S
h
e
l
l
A
c
t
i
o
n
:
:
C
h
o
o
s
e
M
a
p
 
=
>
 
S
e
l
f
:
:
l
e
a
v
e
_
s
h
e
l
l
_
d
i
a
l
o
g
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
h
e
l
l
S
l
i
d
e
K
i
n
d
:
:
S
k
i
r
m
i
s
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
A
p
p
:
:
o
p
e
n
_
c
h
o
o
s
e
_
m
a
p
_
f
r
o
m
_
s
k
i
r
m
i
s
h
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
k
i
r
m
i
s
h
S
h
e
l
l
A
c
t
i
o
n
:
:
G
a
m
e
O
p
t
i
o
n
s
 
=
>
 
S
e
l
f
:
:
o
p
e
n
_
s
k
i
r
m
i
s
h
_
g
a
m
e
_
o
p
t
i
o
n
s
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
k
i
r
m
i
s
h
S
h
e
l
l
A
c
t
i
o
n
:
:
S
e
t
u
p
s
 
=
>
 
S
e
l
f
:
:
o
p
e
n
_
s
k
i
r
m
i
s
h
_
s
e
t
u
p
s
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
k
i
r
m
i
s
h
S
h
e
l
l
A
c
t
i
o
n
:
:
N
o
n
e
 
=
>
 
{
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
V
E
R
A
'
s
 
G
a
m
e
 
O
p
t
i
o
n
s
 
o
v
e
r
 
`
0
x
1
0
2
`
,
 
o
n
 
t
h
e
 
r
u
l
e
s
 
t
h
e
 
p
r
o
f
i
l
e
 
k
e
e
p
s
.
 
 
 
 
f
n
 
o
p
e
n
_
s
k
i
r
m
i
s
h
_
g
a
m
e
_
o
p
t
i
o
n
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
g
a
m
e
_
o
p
t
i
o
n
s
:
:
{
G
a
m
e
O
p
t
i
o
n
s
B
o
x
,
 
M
a
t
c
h
R
u
l
e
s
}
;
 
 
 
 
 
 
 
 
l
e
t
 
p
r
o
f
i
l
e
 
=
 
&
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
;
 
 
 
 
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
M
a
t
c
h
R
u
l
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
w
e
a
p
o
n
_
l
i
m
i
t
:
 
p
r
o
f
i
l
e
.
s
u
p
e
r
w
e
a
p
o
n
_
l
i
m
i
t
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
d
e
f
o
r
m
a
t
i
o
n
:
 
p
r
o
f
i
l
e
.
t
e
r
r
a
i
n
_
d
e
f
o
r
m
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
s
k
i
r
m
i
s
h
_
c
h
e
a
t
s
:
 
p
r
o
f
i
l
e
.
s
k
i
r
m
i
s
h
_
c
h
e
a
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
:
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
s
e
s
s
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
s
h
o
r
t
_
g
a
m
e
:
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
s
h
o
r
t
_
g
a
m
e
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
g
a
m
e
_
o
p
t
i
o
n
s
 
=
 
S
o
m
e
(
G
a
m
e
O
p
t
i
o
n
s
B
o
x
:
:
n
e
w
(
r
u
l
e
s
)
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
O
K
,
 
E
n
t
e
r
 
o
r
 
E
s
c
 
o
n
 
t
h
e
 
G
a
m
e
 
O
p
t
i
o
n
s
 
b
o
x
:
 
i
t
 
c
l
o
s
e
s
,
 
a
n
d
 
t
h
e
 
n
e
x
t
 
 
 
 
/
/
/
 
g
a
m
e
'
s
 
r
u
l
e
s
 
a
n
d
 
V
E
R
A
.
I
N
I
 
t
a
k
e
 
w
h
a
t
 
i
t
 
s
h
o
w
s
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
l
o
s
e
_
s
k
i
r
m
i
s
h
_
g
a
m
e
_
o
p
t
i
o
n
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
h
e
l
l
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
o
p
e
n
)
 
=
 
s
h
e
l
l
.
g
a
m
e
_
o
p
t
i
o
n
s
.
t
a
k
e
(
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
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
n
t
r
o
l
l
e
r
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
;
 
 
 
 
 
 
 
 
i
f
 
c
o
n
t
r
o
l
l
e
r
.
t
o
p
_
i
d
(
)
 
=
=
 
S
o
m
e
(
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
g
a
m
e
_
o
p
t
i
o
n
s
:
:
D
I
A
L
O
G
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
r
o
l
l
e
r
.
p
o
p
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
o
p
e
n
.
r
u
l
e
s
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
p
a
g
e
 
k
e
e
p
s
 
t
h
e
 
s
e
s
s
i
o
n
 
o
p
t
i
o
n
s
 
w
i
t
h
 
i
t
s
 
o
w
n
,
 
a
n
d
 
t
h
e
 
S
h
o
r
t
 
 
 
 
 
 
 
 
/
/
 
G
a
m
e
 
u
n
t
i
c
k
i
n
g
 
B
a
s
e
s
 
m
a
y
 
h
a
v
e
 
u
n
t
i
c
k
e
d
.
 
 
 
 
 
 
 
 
s
h
e
l
l
.
s
e
s
s
i
o
n
 
=
 
r
u
l
e
s
.
s
e
s
s
i
o
n
;
 
 
 
 
 
 
 
 
s
h
e
l
l
.
s
h
o
r
t
_
g
a
m
e
 
=
 
r
u
l
e
s
.
s
h
o
r
t
_
g
a
m
e
;
 
 
 
 
 
 
 
 
l
e
t
 
p
r
o
f
i
l
e
 
=
 
&
m
u
t
 
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
;
 
 
 
 
 
 
 
 
l
e
t
 
s
h
a
r
e
d
_
r
u
l
e
s
_
c
h
a
n
g
e
d
 
=
 
(
p
r
o
f
i
l
e
.
s
u
p
e
r
w
e
a
p
o
n
_
l
i
m
i
t
,
 
p
r
o
f
i
l
e
.
t
e
r
r
a
i
n
_
d
e
f
o
r
m
a
t
i
o
n
)
 
 
 
 
 
 
 
 
 
 
 
 
!
=
 
(
r
u
l
e
s
.
s
u
p
e
r
w
e
a
p
o
n
_
l
i
m
i
t
,
 
r
u
l
e
s
.
t
e
r
r
a
i
n
_
d
e
f
o
r
m
a
t
i
o
n
)
;
 
 
 
 
 
 
 
 
i
f
 
s
h
a
r
e
d
_
r
u
l
e
s
_
c
h
a
n
g
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
f
i
l
e
.
s
u
p
e
r
w
e
a
p
o
n
_
l
i
m
i
t
 
=
 
r
u
l
e
s
.
s
u
p
e
r
w
e
a
p
o
n
_
l
i
m
i
t
;
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
f
i
l
e
.
t
e
r
r
a
i
n
_
d
e
f
o
r
m
a
t
i
o
n
 
=
 
r
u
l
e
s
.
t
e
r
r
a
i
n
_
d
e
f
o
r
m
a
t
i
o
n
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
n
e
x
t
 
o
f
f
l
i
n
e
 
g
a
m
e
 
r
e
a
d
s
 
t
h
e
m
,
 
a
n
d
 
a
 
r
o
o
m
'
s
 
h
o
s
t
 
s
t
a
r
t
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
t
s
 
r
o
o
m
 
w
i
t
h
 
t
h
e
m
.
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
_
s
u
p
e
r
w
e
a
p
o
n
_
l
i
m
i
t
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
r
u
l
e
s
.
s
u
p
e
r
w
e
a
p
o
n
_
l
i
m
i
t
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
_
t
e
r
r
a
i
n
_
d
e
f
o
r
m
a
t
i
o
n
(
r
u
l
e
s
.
t
e
r
r
a
i
n
_
d
e
f
o
r
m
a
t
i
o
n
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
s
h
a
r
e
d
_
r
u
l
e
s
_
c
h
a
n
g
e
d
 
|
|
 
p
r
o
f
i
l
e
.
s
k
i
r
m
i
s
h
_
c
h
e
a
t
s
 
!
=
 
r
u
l
e
s
.
s
k
i
r
m
i
s
h
_
c
h
e
a
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
f
i
l
e
.
s
k
i
r
m
i
s
h
_
c
h
e
a
t
s
 
=
 
r
u
l
e
s
.
s
k
i
r
m
i
s
h
_
c
h
e
a
t
s
;
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
p
e
r
s
i
s
t
e
n
c
e
:
:
o
p
t
i
o
n
s
:
:
p
e
r
s
i
s
t
_
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
o
p
e
n
 
G
a
m
e
 
O
p
t
i
o
n
s
 
b
o
x
 
t
a
k
e
s
 
e
v
e
r
y
 
p
r
e
s
s
,
 
r
e
l
e
a
s
e
 
a
n
d
 
m
o
v
e
 
o
v
e
r
 
 
 
 
/
/
/
 
t
h
e
 
p
a
g
e
;
 
r
e
t
u
r
n
s
 
w
h
e
t
h
e
r
 
i
t
 
i
s
 
o
p
e
n
.
 
 
 
 
/
/
/
 
A
 
f
r
e
s
h
 
E
n
t
e
r
 
o
r
 
E
s
c
a
p
e
 
o
v
e
r
 
t
h
e
 
G
a
m
e
 
O
p
t
i
o
n
s
 
b
o
x
:
 
i
t
s
 
O
K
 
t
a
k
e
s
 
b
o
t
h
 
 
 
 
/
/
/
 
a
n
d
 
t
h
e
 
b
o
x
 
c
l
o
s
e
s
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
s
k
i
r
m
i
s
h
_
g
a
m
e
_
o
p
t
i
o
n
s
_
k
e
y
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
k
e
y
:
 
v
e
r
a
2
0
k
_
g
u
i
:
:
K
e
y
)
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
g
a
m
e
_
o
p
t
i
o
n
s
;
 
 
 
 
 
 
 
 
l
e
t
 
p
a
g
e
 
=
 
s
k
i
r
m
i
s
h
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
c
l
o
s
e
 
=
 
g
a
m
e
_
o
p
t
i
o
n
s
:
:
k
e
y
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
g
a
m
e
_
o
p
t
i
o
n
s
:
:
G
a
m
e
O
p
t
i
o
n
s
L
a
y
o
u
t
:
:
o
v
e
r
(
&
p
a
g
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
k
e
y
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
i
f
 
c
l
o
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
l
o
s
e
_
s
k
i
r
m
i
s
h
_
g
a
m
e
_
o
p
t
i
o
n
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
f
n
 
r
o
u
t
e
_
g
a
m
e
_
o
p
t
i
o
n
s
_
m
o
u
s
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
a
t
:
 
P
o
i
n
t
e
r
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
g
a
m
e
_
o
p
t
i
o
n
s
;
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
g
a
m
e
_
o
p
t
i
o
n
s
.
i
s
_
n
o
n
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
p
a
g
e
 
=
 
s
k
i
r
m
i
s
h
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
p
x
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
(
c
u
e
s
,
 
c
l
o
s
e
)
 
=
 
g
a
m
e
_
o
p
t
i
o
n
s
:
:
p
o
i
n
t
e
r
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
g
a
m
e
_
o
p
t
i
o
n
s
:
:
G
a
m
e
O
p
t
i
o
n
s
L
a
y
o
u
t
:
:
o
v
e
r
(
&
p
a
g
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
t
,
 
 
 
 
 
 
 
 
 
 
 
 
x
,
 
 
 
 
 
 
 
 
 
 
 
 
y
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
p
l
a
y
_
c
u
e
s
(
s
t
a
t
e
,
 
c
u
e
s
)
;
 
 
 
 
 
 
 
 
i
f
 
c
l
o
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
l
o
s
e
_
s
k
i
r
m
i
s
h
_
g
a
m
e
_
o
p
t
i
o
n
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
i
f
 
a
t
 
!
=
 
P
o
i
n
t
e
r
:
:
D
o
w
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
u
p
d
a
t
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
,
 
x
,
 
y
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
S
t
a
r
t
 
G
a
m
e
 
o
n
 
`
0
x
1
0
2
`
 
(
`
0
x
0
0
6
A
C
E
E
0
`
 
c
a
s
e
 
`
0
x
6
1
7
`
)
:
 
v
a
l
i
d
a
t
e
 
a
n
d
 
p
a
c
k
 
 
 
 
/
/
/
 
t
h
e
 
s
e
s
s
i
o
n
,
 
t
h
e
n
 
s
l
i
d
e
 
t
h
e
 
d
i
a
l
o
g
 
o
u
t
 
b
e
f
o
r
e
 
t
h
e
 
l
a
u
n
c
h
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
t
a
r
t
_
g
a
m
e
_
f
r
o
m
_
s
h
e
l
l
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
n
o
t
e
_
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
m
a
t
c
h
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
l
a
u
n
c
h
_
s
e
s
s
i
o
n
(
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
s
t
a
r
t
_
s
k
i
p
s
_
s
i
d
e
_
g
a
t
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
.
s
o
l
o
_
s
k
i
r
m
i
s
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
f
r
o
n
t
e
n
d
_
r
u
l
e
s
.
a
s
_
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
r
a
w
_
s
e
s
s
i
o
n
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
a
t
c
h
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
u
l
t
i
p
l
a
y
e
r
_
s
h
e
l
l
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
l
o
s
e
_
s
h
e
l
l
_
t
r
a
n
s
a
c
t
i
o
n
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
a
w
_
s
e
s
s
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
0
x
0
0
6
A
C
E
E
0
 
p
a
c
k
s
 
t
h
e
 
s
e
s
s
i
o
n
 
a
n
d
 
w
r
i
t
e
s
 
r
e
s
u
l
t
 
0
x
6
1
7
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
r
u
n
n
e
r
 
(
0
x
0
0
6
A
E
2
C
0
)
 
t
h
e
n
 
s
l
i
d
e
s
 
t
h
e
 
d
i
a
l
o
g
 
o
u
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
e
f
o
r
e
 
t
h
e
 
l
a
u
n
c
h
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
s
e
s
s
i
o
n
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
e
a
v
e
_
s
h
e
l
l
_
d
i
a
l
o
g
(
s
t
a
t
e
,
 
S
h
e
l
l
S
l
i
d
e
K
i
n
d
:
:
S
k
i
r
m
i
s
h
,
 
m
o
v
e
 
|
s
t
a
t
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
o
m
m
i
t
_
s
k
i
r
m
i
s
h
_
s
t
a
r
t
(
s
t
a
t
e
,
 
s
e
s
s
i
o
n
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
C
o
u
l
d
 
n
o
t
 
r
e
s
o
l
v
e
 
C
o
o
p
e
r
a
t
i
v
e
 
s
h
e
l
l
 
a
s
s
i
g
n
m
e
n
t
s
:
 
{
e
r
r
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
)
 
=
>
 
S
e
l
f
:
:
s
h
o
w
_
s
k
i
r
m
i
s
h
_
v
a
l
i
d
a
t
i
o
n
_
b
o
x
(
s
t
a
t
e
,
 
&
e
r
r
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
S
t
a
r
t
'
s
 
v
a
l
i
d
a
t
i
o
n
 
b
o
x
 
`
0
x
C
E
`
 
f
o
r
 
`
e
r
r
`
,
 
w
h
i
c
h
 
t
a
k
e
s
 
t
h
e
 
n
a
m
e
 
e
d
i
t
'
s
 
 
 
 
/
/
/
 
f
o
c
u
s
.
 
 
 
 
f
n
 
s
h
o
w
_
s
k
i
r
m
i
s
h
_
v
a
l
i
d
a
t
i
o
n
_
b
o
x
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
e
r
r
:
 
&
c
r
a
t
e
:
:
s
k
i
r
m
i
s
h
_
l
a
u
n
c
h
:
:
L
a
u
n
c
h
V
a
l
i
d
a
t
i
o
n
E
r
r
o
r
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
s
k
i
r
m
i
s
h
_
l
a
u
n
c
h
:
:
L
a
u
n
c
h
V
a
l
i
d
a
t
i
o
n
E
r
r
o
r
 
a
s
 
E
r
r
o
r
;
 
 
 
 
 
 
 
 
l
e
t
 
m
e
s
s
a
g
e
 
=
 
m
a
t
c
h
 
e
r
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
o
r
:
:
M
a
p
C
a
p
a
c
i
t
y
E
x
c
e
e
d
e
d
 
{
 
c
a
p
a
c
i
t
y
,
 
.
.
 
}
 
=
>
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
s
f
_
l
a
b
e
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
T
X
T
_
S
C
E
N
A
R
I
O
_
T
O
O
_
S
M
A
L
L
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
T
h
i
s
 
m
a
p
 
h
a
s
 
a
 
%
d
 
p
l
a
y
e
r
 
m
a
x
.
 
T
h
e
 
m
a
x
 
i
n
c
l
u
d
e
s
 
h
u
m
a
n
 
a
n
d
 
c
o
m
p
u
t
e
r
 
p
l
a
y
e
r
s
.
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
p
l
a
c
e
(
"
%
d
"
,
 
&
c
a
p
a
c
i
t
y
.
t
o
_
s
t
r
i
n
g
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
o
r
:
:
N
o
E
n
a
b
l
e
d
O
p
p
o
n
e
n
t
 
=
>
 
s
t
a
t
e
.
c
s
f
_
l
a
b
e
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
T
X
T
_
N
E
E
D
_
A
T
_
L
E
A
S
T
_
T
W
O
_
P
L
A
Y
E
R
S
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
Y
o
u
 
n
e
e
d
 
a
t
 
l
e
a
s
t
 
t
w
o
 
p
l
a
y
e
r
s
 
t
o
 
s
t
a
r
t
 
t
h
e
 
g
a
m
e
!
"
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
o
r
:
:
S
a
m
e
E
x
p
l
i
c
i
t
T
e
a
m
 
{
 
.
.
 
}
 
=
>
 
s
t
a
t
e
.
c
s
f
_
l
a
b
e
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
T
X
T
_
C
A
N
N
O
T
_
A
L
L
Y
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
M
u
s
t
 
h
a
v
e
 
m
o
r
e
 
t
h
a
n
 
o
n
e
 
t
e
a
m
 
t
o
 
s
t
a
r
t
 
a
 
g
a
m
e
!
"
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
:
 
m
a
p
 
a
r
c
h
i
v
e
s
 
a
r
e
 
o
p
t
i
o
n
a
l
,
 
s
o
 
t
h
e
 
l
i
s
t
 
c
a
n
 
b
e
 
e
m
p
t
y
.
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
o
r
:
:
N
o
S
e
l
e
c
t
e
d
M
a
p
 
=
>
 
c
r
a
t
e
:
:
i
1
8
n
:
:
t
r
(
"
V
E
R
A
:
N
o
M
a
p
s
F
o
u
n
d
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
r
e
t
u
r
n
 
l
o
g
:
:
w
a
r
n
!
(
"
C
o
u
l
d
 
n
o
t
 
s
t
a
r
t
 
s
k
i
r
m
i
s
h
 
s
h
e
l
l
 
s
e
s
s
i
o
n
:
 
{
e
r
r
:
?
}
"
)
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
o
k
 
=
 
s
t
a
t
e
.
c
s
f
_
l
a
b
e
l
(
"
T
X
T
_
O
K
"
,
 
"
O
K
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
h
e
l
l
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
;
 
 
 
 
 
 
 
 
s
h
e
l
l
.
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
 
=
 
S
o
m
e
(
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
m
o
d
a
l
:
:
S
h
e
l
l
B
o
x
:
:
n
o
t
i
c
e
(
m
e
s
s
a
g
e
,
 
o
k
)
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
b
l
u
r
_
p
l
a
y
e
r
_
n
a
m
e
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
s
u
r
e
_
a
c
t
i
v
e
(
V
A
L
I
D
A
T
I
O
N
_
B
O
X
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
S
k
i
r
m
i
s
h
 
C
h
o
o
s
e
 
M
a
p
 
(
`
0
x
5
A
A
`
)
 
a
f
t
e
r
 
`
0
x
1
0
2
`
 
s
l
i
d
 
o
u
t
:
 
`
0
x
6
B
`
 
r
u
n
s
 
o
n
 
 
 
 
/
/
/
 
t
h
e
 
p
a
g
e
'
s
 
m
o
d
e
 
a
n
d
 
m
a
p
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
o
p
e
n
_
c
h
o
o
s
e
_
m
a
p
_
f
r
o
m
_
s
k
i
r
m
i
s
h
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
o
d
e
_
i
d
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
s
e
l
e
c
t
e
d
_
m
o
d
e
.
i
d
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
c
o
r
d
_
i
n
d
e
x
 
=
 
S
e
l
f
:
:
c
u
r
r
e
n
t
_
c
h
o
o
s
e
_
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
o
p
e
n
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
(
s
t
a
t
e
,
 
m
o
d
e
_
i
d
,
 
r
e
c
o
r
d
_
i
n
d
e
x
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
O
p
e
n
s
 
t
h
e
 
s
h
a
r
e
d
 
c
h
o
o
s
e
r
 
o
n
 
t
h
e
 
c
a
l
l
e
r
'
s
 
c
u
r
r
e
n
t
 
m
o
d
e
 
a
n
d
 
m
a
p
.
 
E
a
c
h
 
 
 
 
/
/
/
 
d
i
a
l
o
g
 
s
u
p
p
l
i
e
s
 
i
t
s
 
o
w
n
 
s
e
l
e
c
t
i
o
n
;
 
n
e
i
t
h
e
r
 
w
r
i
t
e
s
 
t
h
e
 
o
t
h
e
r
'
s
 
s
t
a
t
e
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
o
p
e
n
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
s
e
l
e
c
t
e
d
_
m
o
d
e
_
i
d
:
 
i
3
2
,
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
_
r
e
c
o
r
d
_
i
n
d
e
x
:
 
O
p
t
i
o
n
<
u
s
i
z
e
>
,
 
 
 
 
)
 
{
        (state.frontend.skirmish_shell_state.statics).hover("", crate::util::time::Instant::now());
 
 
 
 
 
 
 
 
/
/
 
A
 
f
r
e
s
h
 
`
0
x
6
B
`
:
 
i
t
s
 
w
i
d
g
e
t
s
 
b
u
i
l
d
 
o
n
 
t
h
e
 
f
i
r
s
t
 
s
y
n
c
.
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
c
h
o
o
s
e
_
m
a
p
_
p
a
g
e
:
:
c
l
o
s
e
(
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
)
;
        let current_record_index = if state.frontend.shell_route == ShellRoute::NetworkSetup {
        let layout = choose_map_layout(state);
        // VeraX: the game's data turns the Skirmish map hot reload on, so a
        // map copied after launch appears without a restart. A network lobby
        // keeps its launch snapshot, because the map list is local and peers
        // must still compare the same catalog.
        let network_setup = state.frontend.shell_route == ShellRoute::NetworkSetup;
        let current_record_index =
            if Self::verax_map_reload(state.rules(), network_setup) {
                Self::reload_skirmish_catalog(state, current_record_index)
            } else {
                current_record_index
            };
        let layout = crate::app::frontend::shell_layout::choose_map_layout(state);
 
 
 
 
 
 
 
 
l
e
t
 
s
e
s
s
i
o
n
 
=
 
&
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
;
        let context = if state.frontend.shell_route == ShellRoute::NetworkSetup {
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
o
o
m
 
=
 
s
e
s
s
i
o
n
.
n
e
t
w
o
r
k
_
r
o
o
m
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
C
h
o
o
s
e
M
a
p
C
o
n
t
e
x
t
:
:
N
e
t
w
o
r
k
 
{
                observer: (session.network_setup())
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
_
a
n
d
(
|
l
a
u
n
c
h
|
 
l
a
u
n
c
h
.
l
o
c
a
l
_
p
l
a
y
e
r
(
)
.
i
s
_
o
b
s
e
r
v
e
r
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
o
u
r
n
a
m
e
n
t
_
r
o
o
m
:
 
r
o
o
m
.
t
o
u
r
n
a
m
e
n
t
_
o
r
_
c
l
a
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
l
a
n
_
r
o
o
m
:
 
r
o
o
m
.
c
l
a
n
,
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
C
h
o
o
s
e
M
a
p
C
o
n
t
e
x
t
:
:
S
k
i
r
m
i
s
h
 
 
 
 
 
 
 
 
}
;
        state.frontend.skirmish_shell_state.choose_map_modal = Some(ChooseMapModalState::open(
            context,
            selected_mode_id,
            current_record_index,
            &state.frontend.skirmish_modes,
            state.frontend.scenario_catalog.records(),
            &layout,
        ));
        state.frontend.skirmish_shell_state.choose_map_modal =
            Some(crate::ui::skirmish_shell::ChooseMapModalState::open(
                selected_mode_id,
                current_record_index,
                &state.frontend.skirmish_modes,
                state.frontend.scenario_catalog.records(),
                &layout,
            ));
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
:
 
t
h
e
 
s
t
a
r
r
e
d
 
m
a
p
s
 
l
i
s
t
 
u
n
d
e
r
 
F
a
v
o
r
i
t
e
s
,
 
a
n
d
 
o
n
l
i
n
e
 
r
o
o
m
s
 
l
i
s
t
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
o
n
l
i
n
e
 
m
a
p
 
l
i
b
r
a
r
y
 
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
 
r
o
w
.
 
 
 
 
 
 
 
 
l
e
t
 
f
a
v
o
r
i
t
e
s
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
p
_
l
i
b
r
a
r
y
:
:
r
e
a
d
_
f
a
v
o
r
i
t
e
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
o
n
l
i
n
e
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
p
_
l
i
b
r
a
r
y
:
:
l
i
s
t
e
d
_
i
n
_
c
h
o
o
s
e
_
m
a
p
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
.
a
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
c
r
a
t
e
:
:
a
p
p
:
:
w
o
r
k
e
r
:
:
T
H
R
E
A
D
S
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
a
d
d
_
r
a
n
d
o
m
_
m
a
p
s
_
r
o
w
(
&
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
a
d
d
_
f
a
v
o
r
i
t
e
s
_
r
o
w
(
f
a
v
o
r
i
t
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
n
l
i
n
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
a
d
d
_
o
n
l
i
n
e
_
m
a
p
s
_
r
o
w
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
i
s
t
_
c
o
o
p
e
r
a
t
i
v
e
_
c
a
m
p
a
i
g
n
s
(
s
t
a
t
e
,
 
f
a
l
s
e
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
L
i
s
t
 
f
i
l
e
s
 
o
n
l
y
 
w
h
e
n
 
t
h
e
 
f
o
l
d
e
r
 
i
s
 
v
i
s
i
b
l
e
,
 
i
n
c
l
u
d
i
n
g
 
w
h
e
n
 
S
a
v
e
 
o
r
 
 
 
 
/
/
/
 
D
e
l
e
t
e
 
c
h
a
n
g
e
s
 
i
t
 
i
n
 
t
h
e
 
g
e
n
e
r
a
t
o
r
 
a
b
o
v
e
 
t
h
e
 
c
h
o
o
s
e
r
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
r
e
f
r
e
s
h
_
s
a
v
e
d
_
r
a
n
d
o
m
_
m
a
p
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
d
i
r
 
=
 
S
e
l
f
:
:
r
a
n
d
o
m
_
m
a
p
_
d
i
r
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
h
e
l
l
_
l
a
y
o
u
t
:
:
c
h
o
o
s
e
_
m
a
p
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
m
u
t
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
m
o
d
a
l
|
 
m
o
d
a
l
.
r
a
n
d
o
m
_
m
a
p
s
_
s
e
l
e
c
t
e
d
(
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
e
d
s
 
=
 
d
i
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
d
i
r
|
 
c
r
a
t
e
:
:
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
a
v
e
d
_
s
e
e
d
s
:
:
l
i
s
t
_
s
a
v
e
d
_
s
e
e
d
s
(
&
d
i
r
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
_
o
r
_
d
e
f
a
u
l
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
s
e
t
_
s
a
v
e
d
_
s
e
e
d
s
(
s
e
e
d
s
,
 
&
l
a
y
o
u
t
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
    /// Whether the Skirmish chooser rescans the game directory: VeraX plays
    /// in this game, which the game's own data decides (the per-game switch,
    /// `rules::verax_switch`), and the chooser is the local one. A network
    /// lobby keeps its launch snapshot, because the map list is local and
    /// every peer must still compare the same catalog.
    fn verax_map_reload(
        rules: Option<&crate::rules::ruleset::RuleSet>,
        network_setup: bool,
    ) -> bool {
        !network_setup && rules.is_some_and(|rules| rules.verax())
    }

 
 
 
 
/
/
/
 
V
e
r
a
X
 
m
a
p
 
h
o
t
 
r
e
l
o
a
d
:
 
r
e
-
r
u
n
 
t
h
e
 
r
e
t
a
i
l
 
C
h
o
o
s
e
 
M
a
p
 
s
c
a
n
 
o
v
e
r
 
t
h
e
 
g
a
m
e
 
 
 
 
/
/
/
 
d
i
r
e
c
t
o
r
y
 
a
n
d
 
r
e
p
l
a
c
e
 
t
h
e
 
c
a
t
a
l
o
g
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
 
s
c
a
n
 
r
e
g
i
s
t
e
r
s
 
l
o
o
s
e
 
Y
R
O
 
a
r
c
h
i
v
e
s
;
 
`
r
e
g
i
s
t
e
r
_
l
o
o
s
e
_
y
r
o
_
a
r
c
h
i
v
e
`
 
 
 
 
/
/
/
 
s
k
i
p
s
 
n
a
m
e
s
 
t
h
e
 
m
a
n
a
g
e
r
 
a
l
r
e
a
d
y
 
k
n
o
w
s
,
 
s
o
 
r
e
s
c
a
n
n
i
n
g
 
t
h
e
 
s
a
m
e
 
 
 
 
/
/
/
 
p
r
o
c
e
s
s
-
s
t
i
c
k
y
 
m
a
n
a
g
e
r
 
n
e
i
t
h
e
r
 
d
u
p
l
i
c
a
t
e
s
 
a
r
c
h
i
v
e
s
 
n
o
r
 
l
o
s
e
s
 
i
t
s
 
C
R
C
 
 
 
 
/
/
/
 
c
a
c
h
e
.
 
A
n
 
e
m
p
t
y
 
o
r
 
f
a
i
l
e
d
 
s
c
a
n
 
k
e
e
p
s
 
t
h
e
 
l
a
u
n
c
h
 
l
i
s
t
.
 
 
 
 
f
n
 
r
e
l
o
a
d
_
s
k
i
r
m
i
s
h
_
c
a
t
a
l
o
g
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
_
r
e
c
o
r
d
_
i
n
d
e
x
:
 
O
p
t
i
o
n
<
u
s
i
z
e
>
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
u
s
i
z
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
c
o
n
f
i
g
)
 
=
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
g
a
m
e
_
c
o
n
f
i
g
.
a
s
_
r
e
f
(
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
 
c
u
r
r
e
n
t
_
r
e
c
o
r
d
_
i
n
d
e
x
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
r
a
2
_
d
i
r
 
=
 
c
o
n
f
i
g
.
p
a
t
h
s
.
r
a
2
_
d
i
r
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
e
l
e
c
t
e
d
_
f
i
l
e
 
=
 
c
u
r
r
e
n
t
_
r
e
c
o
r
d
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
i
n
d
e
x
|
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
r
e
c
o
r
d
s
(
)
.
g
e
t
(
i
n
d
e
x
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
e
c
o
r
d
|
 
r
e
c
o
r
d
.
f
i
l
e
_
n
a
m
e
.
c
l
o
n
e
(
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
S
o
m
e
(
a
s
s
e
t
s
)
,
 
c
s
f
)
 
=
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
s
c
e
n
a
r
i
o
_
r
e
s
c
a
n
_
s
o
u
r
c
e
s
(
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
 
c
u
r
r
e
n
t
_
r
e
c
o
r
d
_
i
n
d
e
x
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
r
e
c
o
r
d
s
)
 
=
 
S
e
l
f
:
:
s
c
a
n
_
s
k
i
r
m
i
s
h
_
r
e
c
o
r
d
s
(
&
r
a
2
_
d
i
r
,
 
a
s
s
e
t
s
,
 
c
s
f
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
 
c
u
r
r
e
n
t
_
r
e
c
o
r
d
_
i
n
d
e
x
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
m
a
p
p
e
d
 
=
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
r
e
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
s
e
l
e
c
t
e
d
_
f
i
l
e
.
a
s
_
d
e
r
e
f
(
)
,
 
c
u
r
r
e
n
t
_
r
e
c
o
r
d
_
i
n
d
e
x
,
 
&
r
e
c
o
r
d
s
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
 
=
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
:
:
S
c
e
n
a
r
i
o
C
a
t
a
l
o
g
:
:
f
r
o
m
_
r
e
c
o
r
d
s
(
r
e
c
o
r
d
s
)
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
p
_
l
i
b
r
a
r
y
:
:
a
p
p
e
n
d
_
o
n
l
i
n
e
_
r
e
c
o
r
d
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
r
e
m
a
p
p
e
d
 
 
 
 
}
 
 
 
 
/
/
/
 
O
n
e
 
C
h
o
o
s
e
 
M
a
p
 
s
c
a
n
 
t
h
r
o
u
g
h
 
t
h
e
 
p
r
o
c
e
s
s
 
m
a
n
a
g
e
r
.
 
`
N
o
n
e
`
 
l
e
a
v
e
s
 
t
h
e
 
 
 
 
/
/
/
 
c
a
l
l
e
r
'
s
 
c
a
t
a
l
o
g
 
u
n
t
o
u
c
h
e
d
:
 
n
o
 
S
k
i
r
m
i
s
h
 
s
c
e
n
a
r
i
o
s
 
o
r
 
a
n
 
u
n
r
e
a
d
a
b
l
e
 
 
 
 
/
/
/
 
d
i
r
e
c
t
o
r
y
 
i
s
 
a
 
f
a
i
l
e
d
 
r
e
l
o
a
d
,
 
n
o
t
 
a
n
 
e
m
p
t
y
 
m
a
p
 
l
i
s
t
.
 
 
 
 
f
n
 
s
c
a
n
_
s
k
i
r
m
i
s
h
_
r
e
c
o
r
d
s
(
 
 
 
 
 
 
 
 
r
a
2
_
d
i
r
:
 
&
s
t
d
:
:
p
a
t
h
:
:
P
a
t
h
,
 
 
 
 
 
 
 
 
a
s
s
e
t
s
:
 
&
m
u
t
 
c
r
a
t
e
:
:
a
s
s
e
t
s
:
:
a
s
s
e
t
_
m
a
n
a
g
e
r
:
:
A
s
s
e
t
M
a
n
a
g
e
r
,
 
 
 
 
 
 
 
 
c
s
f
:
 
O
p
t
i
o
n
<
&
c
r
a
t
e
:
:
a
s
s
e
t
s
:
:
c
s
f
_
f
i
l
e
:
:
C
s
f
F
i
l
e
>
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
V
e
c
<
c
r
a
t
e
:
:
m
a
p
:
:
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
s
:
:
S
k
i
r
m
i
s
h
S
c
e
n
a
r
i
o
R
e
c
o
r
d
>
>
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
c
r
a
t
e
:
:
m
a
p
:
:
s
c
e
n
a
r
i
o
_
s
o
u
r
c
e
s
:
:
l
i
s
t
_
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
_
r
e
c
o
r
d
s
_
w
i
t
h
_
a
s
s
e
t
s
(
 
 
 
 
 
 
 
 
 
 
 
 
r
a
2
_
d
i
r
,
 
a
s
s
e
t
s
,
 
c
s
f
,
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
r
e
c
o
r
d
s
)
 
i
f
 
!
r
e
c
o
r
d
s
.
i
s
_
e
m
p
t
y
(
)
 
=
>
 
S
o
m
e
(
r
e
c
o
r
d
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
_
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
"
V
e
r
a
X
 
m
a
p
 
r
e
l
o
a
d
 
f
o
u
n
d
 
n
o
 
S
k
i
r
m
i
s
h
 
s
c
e
n
a
r
i
o
s
;
 
k
e
e
p
i
n
g
 
t
h
e
 
l
a
u
n
c
h
 
l
i
s
t
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
"
V
e
r
a
X
 
m
a
p
 
r
e
l
o
a
d
 
c
o
u
l
d
 
n
o
t
 
s
c
a
n
 
t
h
e
 
g
a
m
e
 
d
i
r
e
c
t
o
r
y
:
 
{
e
r
r
o
r
:
#
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
K
e
e
p
 
t
h
e
 
s
e
l
e
c
t
e
d
 
m
a
p
 
a
c
r
o
s
s
 
a
 
r
e
s
c
a
n
 
b
y
 
f
i
l
e
 
n
a
m
e
.
 
A
 
r
e
m
o
v
e
d
 
m
a
p
 
f
a
l
l
s
 
 
 
 
/
/
/
 
b
a
c
k
 
t
o
 
t
h
e
 
n
e
a
r
e
s
t
 
s
u
r
v
i
v
i
n
g
 
i
n
d
e
x
;
 
a
 
n
e
t
w
o
r
k
 
l
i
s
t
 
o
r
 
a
 
s
t
i
l
l
-
v
a
l
i
d
 
 
 
 
/
/
/
 
i
n
d
e
x
 
i
s
 
u
n
c
h
a
n
g
e
d
.
 
 
 
 
f
n
 
r
e
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
 
 
 
 
 
 
 
 
s
e
l
e
c
t
e
d
_
f
i
l
e
:
 
O
p
t
i
o
n
<
&
s
t
r
>
,
 
 
 
 
 
 
 
 
p
r
e
v
i
o
u
s
:
 
O
p
t
i
o
n
<
u
s
i
z
e
>
,
 
 
 
 
 
 
 
 
r
e
c
o
r
d
s
:
 
&
[
c
r
a
t
e
:
:
m
a
p
:
:
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
s
:
:
S
k
i
r
m
i
s
h
S
c
e
n
a
r
i
o
R
e
c
o
r
d
]
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
u
s
i
z
e
>
 
{
 
 
 
 
 
 
 
 
i
f
 
r
e
c
o
r
d
s
.
i
s
_
e
m
p
t
y
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
e
c
t
e
d
_
f
i
l
e
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
n
a
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
c
o
r
d
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
o
s
i
t
i
o
n
(
|
r
e
c
o
r
d
|
 
r
e
c
o
r
d
.
f
i
l
e
_
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
n
a
m
e
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
_
e
l
s
e
(
|
|
 
p
r
e
v
i
o
u
s
.
m
a
p
(
|
i
n
d
e
x
|
 
i
n
d
e
x
.
m
i
n
(
r
e
c
o
r
d
s
.
l
e
n
(
)
 
-
 
1
)
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
C
o
o
p
e
r
a
t
i
v
e
 
f
i
l
l
s
 
C
h
o
o
s
e
 
M
a
p
'
s
 
l
i
s
t
 
i
t
s
e
l
f
 
(
`
+
0
x
4
C
`
)
,
 
o
n
 
t
h
e
 
n
e
t
w
o
r
k
 
 
 
 
/
/
/
 
o
n
l
y
:
 
S
k
i
r
m
i
s
h
 
n
e
v
e
r
 
l
i
s
t
s
 
t
h
e
 
m
o
d
e
.
 
 
 
 
f
n
 
l
i
s
t
_
c
o
o
p
e
r
a
t
i
v
e
_
c
a
m
p
a
i
g
n
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
c
l
i
c
k
e
d
:
 
b
o
o
l
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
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
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
(
m
o
d
e
_
i
d
,
 
r
e
c
o
r
d
s
)
 
=
 
(
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
s
e
l
e
c
t
e
d
_
m
o
d
e
.
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
f
i
l
t
e
r
e
d
_
r
e
c
o
r
d
_
i
n
d
i
c
e
s
.
c
l
o
n
e
(
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
r
o
w
s
)
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
s
h
e
l
l
_
n
e
t
w
o
r
k
_
s
e
t
u
p
:
:
c
o
o
p
e
r
a
t
i
v
e
_
c
h
o
o
s
e
r
_
r
o
w
s
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
m
o
d
e
_
i
d
,
 
&
r
e
c
o
r
d
s
,
 
c
l
i
c
k
e
d
,
 
 
 
 
 
 
 
 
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
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
c
h
o
o
s
e
_
m
a
p
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
.
a
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
r
e
p
l
a
c
e
_
r
o
w
s
(
r
o
w
s
,
 
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
r
e
c
o
r
d
s
(
)
,
 
&
l
a
y
o
u
t
,
 
c
l
i
c
k
e
d
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
`
[
0
x
A
8
B
2
5
4
]
`
 
a
s
 
t
h
e
 
S
k
i
r
m
i
s
h
 
d
i
a
l
o
g
 
l
e
a
v
e
s
 
i
t
:
 
i
t
s
 
O
n
S
e
t
u
p
 
a
n
d
 
e
a
c
h
 
 
 
 
/
/
/
 
m
a
p
 
c
h
a
n
g
e
 
w
r
i
t
e
 
t
h
e
 
s
e
l
e
c
t
i
o
n
'
s
 
r
e
c
o
r
d
 
(
`
0
x
0
0
6
A
E
B
5
5
`
,
 
`
0
x
0
0
6
A
D
9
6
1
`
,
 
 
 
 
/
/
/
 
`
0
x
0
0
6
A
D
B
4
B
`
)
.
 
 
 
 
f
n
 
n
o
t
e
_
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
S
e
l
f
:
:
c
u
r
r
e
n
t
_
c
h
o
o
s
e
_
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
s
t
a
t
e
)
.
u
n
w
r
a
p
_
o
r
(
0
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
m
u
l
t
i
p
l
a
y
e
r
_
s
h
e
l
l
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
_
s
c
e
n
a
r
i
o
_
i
n
d
e
x
(
i
n
d
e
x
)
;
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
u
r
r
e
n
t
_
c
h
o
o
s
e
_
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
)
 
-
>
 
O
p
t
i
o
n
<
u
s
i
z
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
c
a
t
a
l
o
g
 
=
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
p
 
=
 
c
a
t
a
l
o
g
 
 
 
 
 
 
 
 
 
 
 
 
.
s
h
e
l
l
_
m
a
p
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
s
e
l
e
c
t
e
d
_
m
a
p
_
i
d
x
)
?
;
 
 
 
 
 
 
 
 
(
c
a
t
a
l
o
g
.
r
e
c
o
r
d
s
(
)
.
i
t
e
r
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
p
o
s
i
t
i
o
n
(
|
r
e
c
o
r
d
|
 
r
e
c
o
r
d
.
f
i
l
e
_
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
&
m
a
p
.
f
i
l
e
_
n
a
m
e
)
)
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
l
o
s
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
c
h
o
o
s
e
_
m
a
p
_
p
a
g
e
:
:
c
l
o
s
e
(
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
 
=
 
N
o
n
e
;
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
o
m
m
i
t
_
c
h
o
o
s
e
_
m
a
p
_
s
e
l
e
c
t
i
o
n
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
s
e
l
e
c
t
i
o
n
:
 
C
h
o
o
s
e
M
a
p
S
e
l
e
c
t
i
o
n
,
 
 
 
 
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
c
a
t
a
l
o
g
 
=
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
r
e
c
o
r
d
)
 
=
 
s
e
l
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
c
o
r
d
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
i
|
 
c
a
t
a
l
o
g
.
r
e
c
o
r
d
s
(
)
.
g
e
t
(
i
)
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
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
m
a
p
_
i
d
x
)
 
=
 
(
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
.
i
t
e
r
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
p
o
s
i
t
i
o
n
(
|
m
a
p
|
 
m
a
p
.
f
i
l
e
_
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
&
r
e
c
o
r
d
.
f
i
l
e
_
n
a
m
e
)
)
 
 
 
 
 
 
 
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
i
l
e
 
=
 
&
r
e
c
o
r
d
.
f
i
l
e
_
n
a
m
e
;
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
"
C
h
o
o
s
e
 
M
a
p
 
s
e
l
e
c
t
e
d
 
{
f
i
l
e
}
,
 
b
u
t
 
n
o
 
l
o
a
d
a
b
l
e
 
m
a
p
 
e
n
t
r
y
 
e
x
i
s
t
s
 
y
e
t
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
f
i
l
e
_
n
a
m
e
 
=
 
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
[
m
a
p
_
i
d
x
]
.
f
i
l
e
_
n
a
m
e
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
r
o
u
t
e
 
=
=
 
S
h
e
l
l
R
o
u
t
e
:
:
N
e
t
w
o
r
k
S
e
t
u
p
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
`
+
0
x
1
8
`
 
r
e
a
d
s
 
t
h
e
 
l
i
s
t
'
s
 
s
e
l
e
c
t
e
d
 
r
o
w
 
(
`
0
x
0
0
5
E
6
6
D
0
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
.
a
n
d
_
t
h
e
n
(
|
m
o
d
a
l
|
 
m
o
d
a
l
.
h
i
g
h
l
i
g
h
t
e
d
_
f
i
l
t
e
r
e
d
_
i
n
d
e
x
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
o
d
e
 
=
 
s
e
l
e
c
t
i
o
n
.
m
o
d
e
.
i
d
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
c
r
a
t
e
:
:
a
p
p
:
:
s
h
e
l
l
_
n
e
t
w
o
r
k
_
s
e
t
u
p
:
:
c
o
m
m
i
t
_
m
a
p
_
s
e
l
e
c
t
i
o
n
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
m
o
d
e
,
 
m
a
p
_
i
d
x
,
 
r
o
w
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
s
p
e
c
t
_
e
r
r
(
|
e
r
r
o
r
|
 
l
o
g
:
:
w
a
r
n
!
(
"
C
o
u
l
d
 
n
o
t
 
a
c
c
e
p
t
 
L
A
N
 
m
a
p
 
s
e
l
e
c
t
i
o
n
:
 
{
e
r
r
o
r
:
#
}
"
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
o
k
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
s
h
e
l
l
 
=
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
;
 
 
 
 
 
 
 
 
s
h
e
l
l
.
s
e
l
e
c
t
e
d
_
m
o
d
e
 
=
 
s
e
l
e
c
t
i
o
n
.
m
o
d
e
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
r
e
p
a
i
r
_
t
e
a
m
s
_
f
o
r
_
s
e
l
e
c
t
e
d
_
m
o
d
e
(
s
h
e
l
l
,
 
&
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
p
s
 
=
 
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
a
c
c
e
p
t
_
s
e
l
e
c
t
e
d
_
m
a
p
(
s
h
e
l
l
,
 
m
a
p
s
,
 
m
a
p
_
i
d
x
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
n
o
t
e
_
s
e
l
e
c
t
e
d
_
s
h
e
l
l
_
m
a
p
(
s
t
a
t
e
,
 
&
f
i
l
e
_
n
a
m
e
)
;
 
 
 
 
 
 
 
 
/
/
 
`
0
x
1
0
2
`
 
s
h
o
w
s
 
i
t
s
 
s
t
a
t
i
c
s
 
a
g
a
i
n
 
w
h
e
n
 
i
t
s
 
e
n
t
r
y
 
s
l
i
d
e
 
e
n
d
s
;
 
a
 
c
h
a
n
g
e
d
 
 
 
 
 
 
 
 
/
/
 
g
a
m
e
 
t
y
p
e
 
o
r
 
m
a
p
 
n
a
m
e
 
r
e
s
t
a
r
t
s
 
t
h
a
t
 
r
e
v
e
a
l
 
(
`
0
x
0
0
6
A
D
A
9
9
`
,
 
`
0
x
4
B
2
`
)
.
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
_
m
o
u
s
e
_
d
o
w
n
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
.
i
s
_
n
o
n
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
p
r
e
v
i
e
w
_
z
o
o
m
;
 
 
 
 
 
 
 
 
l
e
t
 
o
v
e
r
 
=
 
 
 
 
 
 
 
 
 
 
 
 
p
r
e
v
i
e
w
_
z
o
o
m
:
:
o
v
e
r
_
b
o
x
(
s
t
a
t
e
,
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
c
h
o
o
s
e
_
m
a
p
_
p
a
g
e
:
:
D
I
A
L
O
G
)
;
 
 
 
 
 
 
 
 
i
f
 
!
p
r
e
v
i
e
w
_
z
o
o
m
:
:
p
r
e
s
s
_
o
n
_
b
o
x
(
s
t
a
t
e
,
 
o
v
e
r
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
D
o
w
n
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
p
o
i
n
t
e
r
 
o
n
 
t
h
e
 
c
h
o
o
s
e
r
'
s
 
w
i
d
g
e
t
s
:
 
t
h
e
i
r
 
c
u
e
s
 
p
l
a
y
,
 
a
 
g
a
m
e
-
t
y
p
e
 
 
 
 
/
/
/
 
c
l
i
c
k
 
l
i
s
t
s
 
t
h
e
 
m
o
d
e
'
s
 
o
w
n
 
r
o
w
s
 
a
n
d
 
a
 
b
u
t
t
o
n
 
a
c
t
s
.
 
 
 
 
f
n
 
c
h
o
o
s
e
_
m
a
p
_
p
o
i
n
t
e
r
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
a
t
:
 
P
o
i
n
t
e
r
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
c
h
o
o
s
e
_
m
a
p
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
p
x
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
.
a
s
_
m
u
t
(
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
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
p
u
t
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
c
h
o
o
s
e
_
m
a
p
_
p
a
g
e
:
:
p
o
i
n
t
e
r
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
y
o
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
r
e
c
o
r
d
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
c
h
o
o
s
e
_
m
a
p
_
l
a
s
t
_
m
o
d
e
_
r
o
w
,
 
 
 
 
 
 
 
 
 
 
 
 
a
t
,
 
 
 
 
 
 
 
 
 
 
 
 
x
,
 
 
 
 
 
 
 
 
 
 
 
 
y
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
p
l
a
y
_
c
u
e
s
(
s
t
a
t
e
,
 
i
n
p
u
t
.
c
u
e
s
)
;
 
 
 
 
 
 
 
 
i
f
 
i
n
p
u
t
.
r
e
b
u
i
l
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
r
e
f
r
e
s
h
_
s
a
v
e
d
_
r
a
n
d
o
m
_
m
a
p
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
i
s
t
_
c
o
o
p
e
r
a
t
i
v
e
_
c
a
m
p
a
i
g
n
s
(
s
t
a
t
e
,
 
t
r
u
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
b
u
t
t
o
n
)
 
=
 
i
n
p
u
t
.
a
c
t
i
v
a
t
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
b
u
t
t
o
n
(
s
t
a
t
e
,
 
b
u
t
t
o
n
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
S
c
r
o
l
l
b
a
r
 
a
r
r
o
w
 
a
u
t
o
-
r
e
p
e
a
t
 
o
n
 
t
h
e
 
c
h
o
o
s
e
r
'
s
 
l
i
s
t
s
;
 
r
e
t
u
r
n
s
 
t
h
e
 
n
e
x
t
 
 
 
 
/
/
/
 
w
a
k
e
 
d
e
a
d
l
i
n
e
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
p
o
l
l
_
c
h
o
o
s
e
_
m
a
p
_
s
c
r
o
l
l
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
O
p
t
i
o
n
<
I
n
s
t
a
n
t
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
c
h
o
o
s
e
_
m
a
p
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
m
o
d
a
l
 
=
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
.
a
s
_
m
u
t
(
)
?
;
 
 
 
 
 
 
 
 
l
e
t
 
(
m
o
v
e
d
,
 
n
e
x
t
)
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
c
h
o
o
s
e
_
m
a
p
_
p
a
g
e
:
:
p
o
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
y
o
u
t
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
i
f
 
m
o
v
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
n
e
x
t
 
 
 
 
}
 
 
 
 
/
/
/
 
A
r
r
o
w
 
r
e
p
e
a
t
 
o
n
 
V
E
R
A
'
s
 
s
c
r
o
l
l
b
a
r
 
b
e
s
i
d
e
 
t
h
e
 
S
k
i
r
m
i
s
h
 
c
o
m
p
u
t
e
r
 
r
o
w
s
;
 
 
 
 
/
/
/
 
r
e
t
u
r
n
s
 
t
h
e
 
n
e
x
t
 
w
a
k
e
 
d
e
a
d
l
i
n
e
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
p
o
l
l
_
s
k
i
r
m
i
s
h
_
o
p
p
o
n
e
n
t
_
s
c
r
o
l
l
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
O
p
t
i
o
n
<
I
n
s
t
a
n
t
>
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
a
p
p
:
:
i
n
p
u
t
:
:
p
r
e
c
e
d
e
n
c
e
:
:
{
I
n
p
u
t
L
a
y
e
r
,
 
S
c
r
e
e
n
P
a
g
e
,
 
i
n
p
u
t
_
l
a
y
e
r
}
;
 
 
 
 
 
 
 
 
i
f
 
i
n
p
u
t
_
l
a
y
e
r
(
s
t
a
t
e
)
 
!
=
 
I
n
p
u
t
L
a
y
e
r
:
:
S
c
r
e
e
n
(
S
c
r
e
e
n
P
a
g
e
:
:
S
k
i
r
m
i
s
h
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
(
c
h
a
n
g
e
d
,
 
n
e
x
t
)
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
p
o
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
i
f
 
c
h
a
n
g
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
n
e
x
t
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
_
m
o
u
s
e
_
u
p
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
.
i
s
_
n
o
n
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
U
p
)
;
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
c
h
o
o
s
e
r
 
b
u
t
t
o
n
 
r
e
l
e
a
s
e
d
 
o
v
e
r
 
i
t
s
 
o
w
n
 
p
r
e
s
s
.
 
 
 
 
f
n
 
c
h
o
o
s
e
_
m
a
p
_
b
u
t
t
o
n
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
f
i
r
e
d
_
b
u
t
t
o
n
:
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
B
u
t
t
o
n
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
c
h
o
o
s
e
_
m
a
p
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
.
a
s
_
m
u
t
(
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
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
E
v
e
r
y
 
w
a
y
 
o
u
t
 
s
l
i
d
e
s
 
`
0
x
6
B
`
 
o
u
t
 
f
i
r
s
t
 
(
`
0
x
0
0
7
7
5
7
E
0
`
 
-
>
 
 
 
 
 
 
 
 
/
/
 
`
S
h
e
l
l
D
i
a
l
o
g
_
_
S
l
i
d
e
O
u
t
A
n
d
W
a
i
t
`
)
;
 
i
t
s
 
r
e
s
u
l
t
 
r
u
n
s
 
a
f
t
e
r
w
a
r
d
s
.
 
 
 
 
 
 
 
 
l
e
t
 
t
h
e
n
:
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
h
e
l
l
_
t
r
a
n
s
i
t
i
o
n
:
:
S
h
e
l
l
E
x
i
t
T
h
e
n
 
=
 
m
a
t
c
h
 
f
i
r
e
d
_
b
u
t
t
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
:
 
a
 
s
a
v
e
d
 
m
a
p
 
o
f
 
t
h
e
 
R
a
n
d
o
m
 
M
a
p
s
 
f
o
l
d
e
r
 
o
p
e
n
s
 
i
n
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
g
e
n
e
r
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
 
l
o
a
d
s
 
i
t
s
 
s
e
e
d
 
a
n
d
 
u
s
e
s
 
i
t
.
 
 
 
 
 
 
 
 
 
 
 
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
B
u
t
t
o
n
:
:
U
s
e
M
a
p
0
x
6
c
5
 
i
f
 
m
o
d
a
l
.
r
a
n
d
o
m
_
m
a
p
s
_
s
e
l
e
c
t
e
d
(
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
s
e
e
d
)
 
=
 
m
o
d
a
l
.
s
e
l
e
c
t
e
d
_
s
a
v
e
d
_
s
e
e
d
(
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
i
l
e
 
=
 
s
e
e
d
.
f
i
l
e
_
n
a
m
e
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
B
o
x
:
:
n
e
w
(
m
o
v
e
 
|
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
o
m
m
i
t
_
c
h
o
o
s
e
_
m
a
p
_
r
a
n
d
o
m
_
m
a
p
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
r
a
n
d
o
m
_
m
a
p
_
s
e
e
d
(
s
t
a
t
e
,
 
&
f
i
l
e
,
 
t
r
u
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
B
u
t
t
o
n
:
:
U
s
e
M
a
p
0
x
6
c
5
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
N
o
 
m
a
p
 
s
e
l
e
c
t
e
d
:
 
U
s
e
 
M
a
p
 
d
o
e
s
 
n
o
t
h
i
n
g
 
(
`
0
x
0
0
5
E
7
1
6
0
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
s
e
l
e
c
t
i
o
n
)
 
=
 
m
o
d
a
l
.
a
c
c
e
p
t
_
s
e
l
e
c
t
i
o
n
(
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
:
 
a
n
 
O
n
l
i
n
e
 
m
a
p
 
i
s
 
d
o
w
n
l
o
a
d
e
d
 
f
i
r
s
t
;
 
t
h
e
 
r
e
s
t
 
o
f
 
U
s
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
M
a
p
 
r
u
n
s
 
o
n
c
e
 
i
t
 
i
s
 
h
e
r
e
 
(
`
m
a
p
_
l
i
b
r
a
r
y
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
p
_
l
i
b
r
a
r
y
:
:
p
r
o
m
p
t
_
d
o
w
n
l
o
a
d
(
s
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
S
e
l
f
:
:
p
r
o
m
p
t
_
c
h
o
o
s
e
_
m
a
p
_
e
j
e
c
t
(
s
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
S
e
l
f
:
:
l
e
a
v
e
_
c
h
o
o
s
e
_
m
a
p
_
f
o
r
_
u
s
e
(
s
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
B
u
t
t
o
n
:
:
C
a
n
c
e
l
0
x
5
c
0
 
=
>
 
B
o
x
:
:
n
e
w
(
S
e
l
f
:
:
c
l
o
s
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
B
u
t
t
o
n
:
:
C
r
e
a
t
e
R
a
n
d
o
m
M
a
p
0
x
5
8
3
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
B
o
x
:
:
n
e
w
(
S
e
l
f
:
:
c
o
m
m
i
t
_
c
h
o
o
s
e
_
m
a
p
_
r
a
n
d
o
m
_
m
a
p
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
:
 
s
t
a
r
s
 
o
r
 
u
n
s
t
a
r
s
 
t
h
e
 
h
i
g
h
l
i
g
h
t
e
d
 
m
a
p
.
 
 
 
 
 
 
 
 
 
 
 
 
C
h
o
o
s
e
M
a
p
M
o
d
a
l
B
u
t
t
o
n
:
:
F
a
v
o
r
i
t
e
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
(
k
e
y
,
 
s
t
a
r
r
e
d
)
)
 
=
 
m
o
d
a
l
.
t
o
g
g
l
e
_
f
a
v
o
r
i
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
r
e
c
o
r
d
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
y
o
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
p
_
l
i
b
r
a
r
y
:
:
s
e
t
_
f
a
v
o
r
i
t
e
(
s
t
a
t
e
,
 
k
e
y
,
 
s
t
a
r
r
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
e
a
v
e
_
s
h
e
l
l
_
d
i
a
l
o
g
(
s
t
a
t
e
,
 
S
h
e
l
l
S
l
i
d
e
K
i
n
d
:
:
C
h
o
o
s
e
M
a
p
,
 
t
h
e
n
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
U
s
e
 
M
a
p
'
s
 
e
j
e
c
t
 
c
h
e
c
k
 
(
`
0
x
0
0
5
E
7
2
A
5
`
)
:
 
w
h
e
n
 
o
c
c
u
p
i
e
d
 
A
I
 
r
o
w
s
 
w
o
u
l
d
 
n
o
t
 
 
 
 
/
/
/
 
f
i
t
 
t
h
e
 
c
h
o
s
e
n
 
m
a
p
,
 
s
h
o
w
 
`
G
U
I
:
E
j
e
c
t
A
I
P
l
a
y
e
r
s
`
 
a
n
d
 
r
e
p
o
r
t
 
i
t
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
p
r
o
m
p
t
_
c
h
o
o
s
e
_
m
a
p
_
e
j
e
c
t
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
s
e
l
e
c
t
i
o
n
:
 
C
h
o
o
s
e
M
a
p
S
e
l
e
c
t
i
o
n
,
 
 
 
 
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
!
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
w
o
u
l
d
_
e
j
e
c
t
_
a
i
(
s
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
m
e
s
s
a
g
e
_
b
o
x
 
=
 
S
o
m
e
(
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
e
c
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
k
i
n
d
:
 
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
K
i
n
d
:
:
E
j
e
c
t
A
i
,
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
U
s
e
 
M
a
p
 
m
u
s
t
 
a
s
k
 
t
o
 
e
j
e
c
t
 
A
I
 
p
l
a
y
e
r
s
:
 
a
n
 
o
c
c
u
p
i
e
d
 
A
I
 
r
o
w
 
a
t
 
o
r
 
 
 
 
/
/
/
 
p
a
s
t
 
t
h
e
 
c
h
o
s
e
n
 
m
a
p
'
s
 
p
l
a
y
e
r
 
l
i
m
i
t
 
(
`
0
x
0
0
5
E
7
2
3
C
`
 
`
0
x
0
0
5
E
6
5
2
0
`
,
 
 
 
 
/
/
/
 
`
0
x
0
0
6
A
C
C
A
0
`
)
.
 
 
 
 
f
n
 
c
h
o
o
s
e
_
m
a
p
_
w
o
u
l
d
_
e
j
e
c
t
_
a
i
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
:
 
C
h
o
o
s
e
M
a
p
S
e
l
e
c
t
i
o
n
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
l
i
m
i
t
)
 
=
 
s
e
l
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
c
o
r
d
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
r
e
c
o
r
d
|
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
r
e
c
o
r
d
s
(
)
.
g
e
t
(
r
e
c
o
r
d
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
e
c
o
r
d
|
 
r
e
c
o
r
d
.
p
l
a
y
e
r
_
c
a
p
a
c
i
t
y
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
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
r
o
u
t
e
 
=
=
 
S
h
e
l
l
R
o
u
t
e
:
:
N
e
t
w
o
r
k
S
e
t
u
p
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
s
s
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
e
t
w
o
r
k
_
s
e
t
u
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
_
a
n
d
(
|
l
a
u
n
c
h
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
a
u
n
c
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
p
p
o
n
e
n
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
y
(
|
a
i
|
 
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
a
i
.
r
a
w
_
s
l
o
t
_
i
n
d
e
x
)
 
>
=
 
l
i
m
i
t
.
m
a
x
(
0
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
a
i
_
r
o
w
s
_
b
e
y
o
n
d
_
l
i
m
i
t
_
o
c
c
u
p
i
e
d
(
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
o
p
p
o
n
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
l
i
m
i
t
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
U
s
e
 
M
a
p
'
s
 
b
o
x
 
(
t
h
e
 
t
w
o
-
b
u
t
t
o
n
 
m
e
s
s
a
g
e
 
b
o
x
 
`
0
x
1
2
0
`
)
 
o
n
 
t
h
e
 
c
o
n
t
r
o
l
l
e
r
 
 
 
 
/
/
/
 
o
v
e
r
 
t
h
e
 
c
h
o
o
s
e
r
,
 
b
u
i
l
t
 
o
n
c
e
 
a
n
d
 
k
e
p
t
 
o
n
 
i
t
s
 
r
e
c
t
s
:
 
O
K
 
g
r
e
y
e
d
 
w
h
i
l
e
 
a
 
 
 
 
/
/
/
 
d
o
w
n
l
o
a
d
 
r
u
n
s
,
 
E
n
t
e
r
 
o
n
 
[
`
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
:
:
d
e
f
a
u
l
t
_
b
u
t
t
o
n
`
]
 
a
n
d
 
 
 
 
/
/
/
 
E
s
c
a
p
e
 
o
n
 
C
a
n
c
e
l
.
 
T
h
e
 
b
o
x
 
a
n
d
 
i
t
s
 
w
i
d
g
e
t
s
'
 
d
i
a
l
o
g
;
 
n
o
n
e
 
w
h
i
l
e
 
n
o
 
b
o
x
 
 
 
 
/
/
/
 
s
h
o
w
s
.
 
 
 
 
f
n
 
s
y
n
c
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
(
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
,
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
m
o
d
a
l
:
:
S
h
e
l
l
B
o
x
,
 
 
 
 
)
>
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
m
o
d
a
l
:
:
c
o
n
t
r
o
l
:
:
C
A
N
C
E
L
;
 
 
 
 
 
 
 
 
u
s
e
 
v
e
r
a
2
0
k
_
g
u
i
:
:
{
P
r
o
p
,
 
V
a
l
u
e
}
;
 
 
 
 
 
 
 
 
l
e
t
 
p
r
o
m
p
t
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
?
.
m
e
s
s
a
g
e
_
b
o
x
?
;
 
 
 
 
 
 
 
 
l
e
t
 
s
h
e
l
l
_
b
o
x
 
=
 
p
r
o
m
p
t
.
s
h
e
l
l
_
b
o
x
(
S
t
r
i
n
g
:
:
n
e
w
(
)
,
 
S
t
r
i
n
g
:
:
n
e
w
(
)
,
 
S
t
r
i
n
g
:
:
n
e
w
(
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
w
,
 
h
)
 
=
 
(
s
t
a
t
e
.
r
e
n
d
e
r
_
w
i
d
t
h
(
)
 
a
s
 
i
3
2
,
 
s
t
a
t
e
.
r
e
n
d
e
r
_
h
e
i
g
h
t
(
)
 
a
s
 
i
3
2
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
t
s
 
=
 
s
h
e
l
l
_
b
o
x
.
p
a
r
t
s
(
w
,
 
h
,
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
g
e
o
m
:
:
R
E
T
A
I
L
_
S
C
A
L
E
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
n
t
r
o
l
l
e
r
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
;
 
 
 
 
 
 
 
 
i
f
 
c
o
n
t
r
o
l
l
e
r
.
t
o
p
_
i
d
(
)
 
!
=
 
S
o
m
e
(
s
h
e
l
l
_
b
o
x
.
d
i
a
l
o
g
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
r
o
l
l
e
r
.
c
l
o
s
e
(
s
h
e
l
l
_
b
o
x
.
d
i
a
l
o
g
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
r
o
l
l
e
r
.
p
u
s
h
_
m
o
d
a
l
(
s
h
e
l
l
_
b
o
x
.
d
i
a
l
o
g
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
m
e
n
u
_
p
a
g
e
:
:
s
y
n
c
_
n
o
d
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
s
h
e
l
l
_
b
o
x
.
d
i
a
l
o
g
,
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
h
e
l
l
_
b
o
x
.
n
o
d
e
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
|
i
d
|
 
p
a
r
t
s
.
r
e
c
t
_
o
f
(
i
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
h
e
l
l
_
b
o
x
.
e
n
a
b
l
e
d
(
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
f
o
r
 
b
 
i
n
 
&
s
h
e
l
l
_
b
o
x
.
b
u
t
t
o
n
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
e
f
a
u
l
t
 
=
 
V
a
l
u
e
:
:
B
o
o
l
(
b
.
i
d
 
=
=
 
p
r
o
m
p
t
.
d
e
f
a
u
l
t
_
b
u
t
t
o
n
(
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
r
o
l
l
e
r
.
s
e
t
_
p
r
o
p
(
s
h
e
l
l
_
b
o
x
.
d
i
a
l
o
g
,
 
b
.
i
d
,
 
P
r
o
p
:
:
D
e
f
a
u
l
t
,
 
d
e
f
a
u
l
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
a
n
c
e
l
 
=
 
V
a
l
u
e
:
:
B
o
o
l
(
b
.
i
d
 
=
=
 
C
A
N
C
E
L
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
r
o
l
l
e
r
.
s
e
t
_
p
r
o
p
(
s
h
e
l
l
_
b
o
x
.
d
i
a
l
o
g
,
 
b
.
i
d
,
 
P
r
o
p
:
:
C
a
n
c
e
l
,
 
c
a
n
c
e
l
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
o
m
e
(
(
p
r
o
m
p
t
,
 
s
h
e
l
l
_
b
o
x
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
p
o
i
n
t
e
r
 
m
e
s
s
a
g
e
 
(
`
d
o
w
n
`
;
 
`
N
o
n
e
`
 
m
o
v
e
s
)
 
w
h
i
l
e
 
U
s
e
 
M
a
p
'
s
 
b
o
x
 
s
h
o
w
s
:
 
 
 
 
/
/
/
 
i
t
s
 
o
w
n
e
r
-
d
r
a
w
 
b
u
t
t
o
n
s
 
(
`
0
x
0
0
6
1
2
B
7
0
`
)
 
p
l
a
y
 
G
U
I
M
a
i
n
B
u
t
t
o
n
S
o
u
n
d
 
o
n
 
t
h
e
 
 
 
 
/
/
/
 
p
r
e
s
s
 
a
n
d
 
a
n
s
w
e
r
 
o
n
 
t
h
e
 
r
e
l
e
a
s
e
 
o
v
e
r
 
t
h
e
i
r
 
o
w
n
 
p
r
e
s
s
.
 
D
o
w
n
l
o
a
d
 
t
a
k
e
s
 
 
 
 
/
/
/
 
n
o
 
p
r
e
s
s
 
w
h
i
l
e
 
i
t
 
r
u
n
s
.
 
F
a
l
s
e
 
w
h
e
n
 
n
o
 
b
o
x
 
s
h
o
w
s
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
p
o
i
n
t
e
r
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
d
o
w
n
:
 
O
p
t
i
o
n
<
b
o
o
l
>
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
m
o
d
a
l
:
:
c
o
n
t
r
o
l
:
:
O
K
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
(
p
r
o
m
p
t
,
 
s
h
e
l
l
_
b
o
x
)
)
 
=
 
S
e
l
f
:
:
s
y
n
c
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
s
t
a
t
e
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
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
(
w
,
 
h
)
 
=
 
(
s
t
a
t
e
.
r
e
n
d
e
r
_
w
i
d
t
h
(
)
 
a
s
 
i
3
2
,
 
s
t
a
t
e
.
r
e
n
d
e
r
_
h
e
i
g
h
t
(
)
 
a
s
 
i
3
2
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
t
s
 
=
 
s
h
e
l
l
_
b
o
x
.
p
a
r
t
s
(
w
,
 
h
,
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
g
e
o
m
:
:
R
E
T
A
I
L
_
S
C
A
L
E
)
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
i
d
)
 
=
 
S
e
l
f
:
:
s
h
e
l
l
_
b
o
x
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
&
s
h
e
l
l
_
b
o
x
,
 
&
p
a
r
t
s
,
 
d
o
w
n
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
a
n
s
w
e
r
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
s
t
a
t
e
,
 
p
r
o
m
p
t
,
 
i
d
 
=
=
 
O
K
)
;
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
d
r
o
p
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
s
t
a
t
e
,
 
&
s
h
e
l
l
_
b
o
x
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
d
i
a
l
o
g
 
u
n
d
e
r
 
t
h
e
 
b
o
x
 
s
e
e
s
 
t
h
e
 
p
o
i
n
t
e
r
 
w
h
e
r
e
 
i
t
 
l
e
t
 
g
o
.
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
m
o
u
s
e
_
m
o
v
e
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
d
o
w
n
.
i
s
_
s
o
m
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
T
a
k
e
s
 
t
h
e
 
a
n
s
w
e
r
e
d
 
b
o
x
'
s
 
w
i
d
g
e
t
s
 
o
f
f
 
t
h
e
 
c
o
n
t
r
o
l
l
e
r
.
 
 
 
 
f
n
 
d
r
o
p
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
s
h
e
l
l
_
b
o
x
:
 
&
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
m
o
d
a
l
:
:
S
h
e
l
l
B
o
x
)
 
{
 
 
 
 
 
 
 
 
i
f
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
.
i
s
_
n
o
n
e
_
o
r
(
|
m
o
d
a
l
|
 
m
o
d
a
l
.
m
e
s
s
a
g
e
_
b
o
x
.
i
s
_
n
o
n
e
(
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
c
l
o
s
e
(
s
h
e
l
l
_
b
o
x
.
d
i
a
l
o
g
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
m
o
u
s
e
_
d
o
w
n
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
S
o
m
e
(
t
r
u
e
)
)
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
m
o
u
s
e
_
u
p
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
S
o
m
e
(
f
a
l
s
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
n
s
w
e
r
s
 
U
s
e
 
M
a
p
'
s
 
b
o
x
 
w
i
t
h
 
O
K
 
(
`
o
k
`
)
 
o
r
 
C
a
n
c
e
l
.
 
O
K
 
g
o
e
s
 
o
n
 
t
o
 
U
s
e
 
 
 
 
/
/
/
 
M
a
p
'
s
 
c
l
o
s
e
;
 
f
o
r
 
a
 
m
a
p
 
j
u
s
t
 
d
o
w
n
l
o
a
d
e
d
 
i
t
 
f
i
r
s
t
 
a
s
k
s
 
t
o
 
e
j
e
c
t
 
A
I
 
 
 
 
/
/
/
 
p
l
a
y
e
r
s
,
 
a
s
 
U
s
e
 
M
a
p
 
d
o
e
s
 
f
o
r
 
a
 
m
a
p
 
t
h
a
t
 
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
 
h
e
r
e
.
 
D
o
w
n
l
o
a
d
 
 
 
 
/
/
/
 
f
e
t
c
h
e
s
 
t
h
e
 
m
a
p
,
 
a
n
d
 
C
a
n
c
e
l
 
k
e
e
p
s
 
t
h
e
 
c
h
o
o
s
e
r
.
 
 
 
 
f
n
 
a
n
s
w
e
r
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
p
r
o
m
p
t
:
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
,
 
 
 
 
 
 
 
 
o
k
:
 
b
o
o
l
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
A
n
s
w
e
r
 
a
s
 
A
n
s
w
e
r
;
 
 
 
 
 
 
 
 
l
e
t
 
m
o
d
a
l
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
m
a
t
c
h
 
p
r
o
m
p
t
.
a
n
s
w
e
r
(
o
k
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
A
n
s
w
e
r
:
:
U
s
e
M
a
p
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
c
h
o
o
s
e
r
 
t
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
 
r
u
n
 
h
i
d
 
c
l
o
s
e
s
 
w
i
t
h
o
u
t
 
a
 
s
l
i
d
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
(
`
0
x
0
0
6
0
8
0
7
0
`
 
r
e
t
u
r
n
s
 
w
h
i
l
e
 
i
t
 
i
s
 
i
n
v
i
s
i
b
l
e
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
m
o
d
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
m
e
s
s
a
g
e
_
b
o
x
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
p
r
o
m
p
t
.
k
i
n
d
 
=
=
 
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
K
i
n
d
:
:
D
o
w
n
l
o
a
d
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
S
e
l
f
:
:
p
r
o
m
p
t
_
c
h
o
o
s
e
_
m
a
p
_
e
j
e
c
t
(
s
t
a
t
e
,
 
p
r
o
m
p
t
.
s
e
l
e
c
t
i
o
n
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
e
a
v
e
_
c
h
o
o
s
e
_
m
a
p
_
f
o
r
_
u
s
e
(
s
t
a
t
e
,
 
p
r
o
m
p
t
.
s
e
l
e
c
t
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
A
n
s
w
e
r
:
:
D
o
w
n
l
o
a
d
 
=
>
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
p
_
l
i
b
r
a
r
y
:
:
s
t
a
r
t
_
d
o
w
n
l
o
a
d
(
s
t
a
t
e
,
 
p
r
o
m
p
t
.
s
e
l
e
c
t
i
o
n
)
,
 
 
 
 
 
 
 
 
 
 
 
 
A
n
s
w
e
r
:
:
C
l
o
s
e
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
m
o
d
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
c
l
o
s
e
_
p
r
o
m
p
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
m
a
p
_
l
i
b
r
a
r
y
:
:
c
a
n
c
e
l
_
d
o
w
n
l
o
a
d
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
A
n
s
w
e
r
:
:
W
a
i
t
 
=
>
 
{
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
V
E
R
A
:
 
a
 
p
r
i
n
t
a
b
l
e
 
k
e
y
 
o
r
 
B
a
c
k
s
p
a
c
e
 
w
h
i
l
e
 
C
h
o
o
s
e
 
M
a
p
 
s
h
o
w
s
 
e
d
i
t
s
 
i
t
s
 
 
 
 
/
/
/
 
s
e
a
r
c
h
 
l
i
n
e
.
 
F
a
l
s
e
 
f
o
r
 
o
t
h
e
r
 
k
e
y
s
,
 
a
n
d
 
w
h
i
l
e
 
a
 
b
o
x
 
o
r
 
t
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
 
 
 
 
/
/
/
 
r
u
n
 
i
s
 
o
v
e
r
 
t
h
e
 
c
h
o
o
s
e
r
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
k
e
y
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
e
v
e
n
t
:
 
&
w
i
n
i
t
:
:
e
v
e
n
t
:
:
K
e
y
E
v
e
n
t
,
 
 
 
 
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
!
e
v
e
n
t
.
s
t
a
t
e
.
i
s
_
p
r
e
s
s
e
d
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
e
v
e
n
t
.
p
h
y
s
i
c
a
l
_
k
e
y
 
=
=
 
P
h
y
s
i
c
a
l
K
e
y
:
:
C
o
d
e
(
K
e
y
C
o
d
e
:
:
B
a
c
k
s
p
a
c
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
c
k
s
p
a
c
e
 
=
 
v
e
r
a
2
0
k
_
g
u
i
:
:
I
n
p
u
t
E
v
e
n
t
:
:
K
e
y
(
v
e
r
a
2
0
k
_
g
u
i
:
:
K
e
y
:
:
B
a
c
k
s
p
a
c
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
i
n
p
u
t
(
s
t
a
t
e
,
 
b
a
c
k
s
p
a
c
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
t
y
p
e
d
 
=
 
e
v
e
n
t
.
t
e
x
t
.
a
s
_
d
e
r
e
f
(
)
.
u
n
w
r
a
p
_
o
r
_
d
e
f
a
u
l
t
(
)
;
 
 
 
 
 
 
 
 
t
y
p
e
d
.
c
h
a
r
s
(
)
.
a
n
y
(
|
c
h
|
 
!
c
h
.
i
s
_
c
o
n
t
r
o
l
(
)
)
 
&
&
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
s
e
a
r
c
h
_
t
e
x
t
(
s
t
a
t
e
,
 
t
y
p
e
d
)
 
 
 
 
}
 
 
 
 
/
/
/
 
V
E
R
A
'
s
 
E
s
c
 
m
e
n
u
 
(
`
a
p
p
:
:
s
h
e
l
l
_
m
e
n
u
`
)
:
 
E
s
c
 
s
t
a
y
s
 
w
i
t
h
 
t
h
e
 
s
e
e
d
 
b
r
o
w
s
e
r
,
 
 
 
 
/
/
/
 
a
 
v
a
l
i
d
a
t
i
o
n
 
b
o
x
,
 
t
h
e
 
G
a
m
e
 
O
p
t
i
o
n
s
 
b
o
x
 
a
n
d
 
a
 
c
h
o
o
s
e
r
'
s
 
p
r
o
m
p
t
,
 
a
n
d
 
 
 
 
/
/
/
 
d
o
e
s
 
n
o
t
h
i
n
g
 
w
h
i
l
e
 
a
 
r
a
n
d
o
m
 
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
e
s
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
s
k
i
r
m
i
s
h
_
l
e
a
v
e
s
_
e
s
c
a
p
e
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
h
e
l
l
 
=
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
;
 
 
 
 
 
 
 
 
s
h
e
l
l
.
s
a
v
e
d
_
s
e
e
d
_
b
r
o
w
s
e
r
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
h
e
l
l
.
s
e
t
u
p
s
_
b
r
o
w
s
e
r
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
h
e
l
l
.
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
h
e
l
l
.
g
a
m
e
_
o
p
t
i
o
n
s
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
h
e
l
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
n
o
n
e
_
o
r
(
|
m
o
d
a
l
|
 
m
o
d
a
l
.
m
e
s
s
a
g
e
_
b
o
x
.
i
s
_
n
o
n
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
h
e
l
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
a
n
d
o
m
_
m
a
p
_
s
e
t
u
p
_
m
o
d
a
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
n
o
n
e
_
o
r
(
|
m
o
d
a
l
|
 
!
m
o
d
a
l
.
g
e
n
e
r
a
t
i
n
g
)
 
 
 
 
}
 
 
 
 
/
/
/
 
E
n
t
e
r
 
o
r
 
E
s
c
a
p
e
 
o
n
 
U
s
e
 
M
a
p
'
s
 
b
o
x
,
 
t
h
r
o
u
g
h
 
i
t
s
 
w
i
d
g
e
t
s
:
 
E
n
t
e
r
 
i
t
s
 
 
 
 
/
/
/
 
d
e
f
a
u
l
t
 
b
u
t
t
o
n
 
(
[
`
C
h
o
o
s
e
M
a
p
P
r
o
m
p
t
:
:
d
e
f
a
u
l
t
_
b
u
t
t
o
n
`
]
)
,
 
E
s
c
a
p
e
 
C
a
n
c
e
l
.
 
 
 
 
/
/
/
 
W
h
i
l
e
 
t
h
e
 
d
o
w
n
l
o
a
d
 
r
u
n
s
,
 
E
n
t
e
r
 
d
o
e
s
 
n
o
t
h
i
n
g
 
a
n
d
 
E
s
c
a
p
e
 
c
a
n
c
e
l
s
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
a
n
s
w
e
r
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
k
e
y
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
e
n
t
e
r
:
 
b
o
o
l
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
m
o
d
a
l
:
:
c
o
n
t
r
o
l
:
:
O
K
;
 
 
 
 
 
 
 
 
u
s
e
 
v
e
r
a
2
0
k
_
g
u
i
:
:
{
I
n
p
u
t
E
v
e
n
t
,
 
K
e
y
}
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
(
p
r
o
m
p
t
,
 
s
h
e
l
l
_
b
o
x
)
)
 
=
 
S
e
l
f
:
:
s
y
n
c
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
s
t
a
t
e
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
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
i
f
 
e
n
t
e
r
 
{
 
K
e
y
:
:
E
n
t
e
r
 
}
 
e
l
s
e
 
{
 
K
e
y
:
:
E
s
c
a
p
e
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
n
t
r
o
l
l
e
r
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
;
 
 
 
 
 
 
 
 
c
o
n
t
r
o
l
l
e
r
.
o
n
_
i
n
p
u
t
(
I
n
p
u
t
E
v
e
n
t
:
:
K
e
y
(
k
e
y
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
a
w
 
=
 
c
o
n
t
r
o
l
l
e
r
.
d
r
a
i
n
_
e
v
e
n
t
s
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
v
e
n
t
s
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
p
a
g
e
:
:
p
a
g
e
_
e
v
e
n
t
s
(
c
o
n
t
r
o
l
l
e
r
.
g
u
i
(
)
,
 
r
a
w
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
n
s
w
e
r
 
=
 
e
v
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
f
i
n
d
_
m
a
p
(
|
e
v
e
n
t
|
 
m
a
t
c
h
 
e
v
e
n
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
p
a
g
e
:
:
P
a
g
e
E
v
e
n
t
:
:
A
c
t
i
v
a
t
e
d
(
i
d
)
 
=
>
 
S
o
m
e
(
i
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
N
o
n
e
,
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
i
d
)
 
=
 
a
n
s
w
e
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
a
n
s
w
e
r
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
s
t
a
t
e
,
 
p
r
o
m
p
t
,
 
i
d
 
=
=
 
O
K
)
;
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
d
r
o
p
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
(
s
t
a
t
e
,
 
&
s
h
e
l
l
_
b
o
x
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
U
s
e
 
M
a
p
,
 
a
f
t
e
r
 
`
0
x
6
B
`
'
s
 
s
l
i
d
e
-
o
u
t
 
(
n
o
n
e
 
w
h
i
l
e
 
t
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
 
r
u
n
 
 
 
 
/
/
/
 
h
i
d
e
s
 
i
t
)
:
 
c
o
m
m
i
t
 
t
h
e
 
s
e
l
e
c
t
i
o
n
,
 
c
l
o
s
e
 
t
h
e
 
c
h
o
o
s
e
r
;
 
`
0
x
1
0
2
`
 
s
h
o
w
s
 
 
 
 
/
/
/
 
a
g
a
i
n
 
a
n
d
 
r
e
p
l
a
y
s
 
i
t
s
 
e
n
t
r
y
 
s
l
i
d
e
.
 
A
 
s
e
l
e
c
t
i
o
n
 
t
h
a
t
 
c
a
n
n
o
t
 
c
o
m
m
i
t
 
 
 
 
/
/
/
 
k
e
e
p
s
 
t
h
e
 
c
h
o
o
s
e
r
,
 
w
h
i
c
h
 
s
h
o
w
s
 
a
g
a
i
n
 
i
f
 
i
t
 
w
a
s
 
h
i
d
d
e
n
.
 
 
 
 
/
/
/
 
U
s
e
 
M
a
p
'
s
 
s
l
i
d
e
-
o
u
t
:
 
t
h
e
 
s
e
l
e
c
t
i
o
n
 
w
a
i
t
s
 
i
n
 
t
h
e
 
c
h
o
o
s
e
r
 
 
 
 
/
/
/
 
(
[
`
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
C
h
o
o
s
e
M
a
p
M
o
d
a
l
S
t
a
t
e
:
:
u
s
e
_
s
e
l
e
c
t
i
o
n
`
]
)
,
 
 
 
 
/
/
/
 
w
h
e
r
e
 
a
 
c
a
t
a
l
o
g
 
c
h
a
n
g
e
 
d
u
r
i
n
g
 
t
h
e
 
s
l
i
d
e
 
r
e
m
a
p
s
 
i
t
,
 
a
n
d
 
i
s
 
c
o
m
m
i
t
t
e
d
 
 
 
 
/
/
/
 
o
n
c
e
 
t
h
e
 
s
l
i
d
e
 
e
n
d
s
.
 
 
 
 
f
n
 
l
e
a
v
e
_
c
h
o
o
s
e
_
m
a
p
_
f
o
r
_
u
s
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
:
 
C
h
o
o
s
e
M
a
p
S
e
l
e
c
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
u
s
e
_
s
e
l
e
c
t
i
o
n
 
=
 
S
o
m
e
(
s
e
l
e
c
t
i
o
n
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
e
a
v
e
_
s
h
e
l
l
_
d
i
a
l
o
g
(
s
t
a
t
e
,
 
S
h
e
l
l
S
l
i
d
e
K
i
n
d
:
:
C
h
o
o
s
e
M
a
p
,
 
|
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
s
e
l
e
c
t
i
o
n
)
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
.
a
n
d
_
t
h
e
n
(
|
m
o
d
a
l
|
 
m
o
d
a
l
.
u
s
e
_
s
e
l
e
c
t
i
o
n
.
t
a
k
e
(
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
A
p
p
:
:
c
o
m
m
i
t
_
c
h
o
o
s
e
_
m
a
p
_
u
s
e
(
s
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
o
m
m
i
t
_
c
h
o
o
s
e
_
m
a
p
_
u
s
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
:
 
C
h
o
o
s
e
M
a
p
S
e
l
e
c
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
i
f
 
S
e
l
f
:
:
c
o
m
m
i
t
_
c
h
o
o
s
e
_
m
a
p
_
s
e
l
e
c
t
i
o
n
(
s
t
a
t
e
,
 
s
e
l
e
c
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
l
o
s
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
s
h
o
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
`
0
x
6
B
`
'
s
 
s
l
i
d
e
-
o
u
t
 
h
a
s
 
r
u
n
 
f
o
r
 
C
r
e
a
t
e
 
R
a
n
d
o
m
 
M
a
p
:
 
t
h
e
 
c
h
o
o
s
e
r
 
h
i
d
e
s
 
 
 
 
/
/
/
 
(
`
0
x
0
0
5
E
6
A
0
B
`
)
 
w
h
i
l
e
 
t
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
 
d
i
a
l
o
g
 
`
0
x
1
0
5
`
 
r
u
n
s
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
o
m
m
i
t
_
c
h
o
o
s
e
_
m
a
p
_
r
a
n
d
o
m
_
m
a
p
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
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
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
m
o
d
a
l
.
h
i
d
e
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
r
e
v
i
o
u
s
 
=
 
m
o
d
a
l
.
c
a
n
c
e
l
_
s
e
l
e
c
t
i
o
n
(
)
;
 
 
 
 
 
 
 
 
/
/
 
A
r
e
s
.
d
l
l
 
i
s
 
l
o
a
d
e
d
 
w
h
e
n
 
t
h
e
 
g
a
m
e
 
i
s
 
r
e
a
d
 
t
h
e
 
A
r
e
s
 
w
a
y
:
 
i
t
 
r
e
a
d
s
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
u
r
b
a
n
-
a
r
e
a
s
 
s
e
t
t
i
n
g
,
 
a
n
d
 
t
h
e
 
d
i
a
l
o
g
 
l
i
s
t
s
 
A
r
e
s
'
 
e
n
t
r
i
e
s
 
a
n
d
 
 
 
 
 
 
 
 
/
/
 
s
h
o
w
s
 
i
t
s
 
U
r
b
a
n
 
A
r
e
a
s
 
b
o
x
.
 
 
 
 
 
 
 
 
l
e
t
 
a
r
e
s
 
=
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
r
e
a
d
s
_
a
r
e
s
_
w
a
y
(
)
;
 
 
 
 
 
 
 
 
i
f
 
a
r
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
t
t
i
n
g
s
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
n
a
g
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
c
r
a
t
e
:
:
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
R
m
g
S
e
t
t
i
n
g
s
:
:
l
o
a
d
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
_
o
r
_
d
e
f
a
u
l
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
u
l
t
i
p
l
a
y
e
r
_
s
h
e
l
l
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
g
e
n
e
r
a
t
e
_
u
r
b
a
n
_
a
r
e
a
s
_
o
n
c
e
(
&
s
e
t
t
i
n
g
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
o
p
t
i
o
n
s
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
m
u
l
t
i
p
l
a
y
e
r
_
s
h
e
l
l
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
r
a
n
d
o
m
_
m
a
p
_
o
p
t
i
o
n
s
_
f
o
r
_
s
e
t
u
p
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
v
a
i
l
a
b
l
e
 
=
 
S
e
l
f
:
:
r
a
n
d
o
m
_
m
a
p
_
d
i
r
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
_
a
n
d
(
|
d
i
r
|
 
c
r
a
t
e
:
:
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
a
v
e
d
_
s
e
e
d
s
:
:
s
a
v
e
d
_
s
e
e
d
s
_
a
v
a
i
l
a
b
l
e
(
&
d
i
r
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
m
o
d
a
l
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
R
a
n
d
o
m
M
a
p
S
e
t
u
p
M
o
d
a
l
S
t
a
t
e
:
:
o
p
e
n
(
 
 
 
 
 
 
 
 
 
 
 
 
o
p
t
i
o
n
s
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
p
r
e
v
i
o
u
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
v
a
i
l
a
b
l
e
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
r
o
u
t
e
 
=
=
 
S
h
e
l
l
R
o
u
t
e
:
:
N
e
t
w
o
r
k
S
e
t
u
p
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
u
s
e
_
n
e
t
w
o
r
k
_
p
l
a
y
e
r
_
l
i
m
i
t
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
m
o
d
a
l
.
a
r
e
s
 
=
 
a
r
e
s
;
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
:
 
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
 
p
r
e
s
e
t
s
,
 
f
o
r
 
t
h
e
 
P
r
e
s
e
t
s
 
b
u
t
t
o
n
.
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
d
i
r
)
 
=
 
S
e
l
f
:
:
r
a
n
d
o
m
_
m
a
p
_
d
i
r
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
o
d
a
l
.
c
u
s
t
o
m
_
p
r
e
s
e
t
s
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
s
h
e
l
l
_
r
a
n
d
o
m
_
m
a
p
:
:
l
o
a
d
_
c
u
s
t
o
m
_
p
r
e
s
e
t
s
(
&
d
i
r
,
 
a
r
e
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
r
a
n
d
o
m
_
m
a
p
_
s
e
t
u
p
_
m
o
d
a
l
 
=
 
S
o
m
e
(
m
o
d
a
l
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
n
a
m
e
 
b
o
x
 
`
0
x
6
A
0
`
 
l
o
s
e
s
 
t
h
e
 
k
e
y
b
o
a
r
d
 
f
o
c
u
s
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
b
l
u
r
_
p
l
a
y
e
r
_
n
a
m
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
a
g
e
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
D
I
A
L
O
G
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
f
o
c
u
s
_
c
o
n
t
r
o
l
(
p
a
g
e
,
 
N
o
n
e
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
`
0
x
1
0
2
`
'
s
 
p
r
o
c
 
r
u
n
s
 
t
h
e
 
c
o
m
m
o
n
 
h
a
n
d
l
e
r
 
f
i
r
s
t
 
(
`
0
x
0
0
6
A
E
4
0
A
`
)
:
 
e
v
e
r
y
 
 
 
 
/
/
/
 
m
o
v
e
 
w
r
i
t
e
s
 
t
h
e
 
h
e
l
p
,
 
w
h
i
c
h
 
r
e
p
a
i
n
t
s
 
t
h
e
 
s
t
a
t
u
s
 
l
i
n
e
.
 
A
 
t
r
a
c
k
b
a
r
 
 
 
 
/
/
/
 
h
o
l
d
i
n
g
 
t
h
e
 
m
o
u
s
e
 
k
e
e
p
s
 
t
h
e
 
d
i
a
l
o
g
'
s
 
h
i
t
 
t
e
s
t
 
(
`
W
M
_
N
C
H
I
T
T
E
S
T
`
,
 
 
 
 
/
/
/
 
`
0
x
0
0
6
2
2
C
C
B
`
)
 
f
r
o
m
 
r
u
n
n
i
n
g
 
u
n
t
i
l
 
t
h
e
 
r
e
l
e
a
s
e
.
 
 
 
 
f
n
 
u
p
d
a
t
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
x
:
 
i
3
2
,
 
y
:
 
i
3
2
)
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
{
S
k
i
r
m
i
s
h
H
o
v
e
r
T
a
r
g
e
t
,
 
p
a
g
e
}
;
 
 
 
 
 
 
 
 
l
e
t
 
s
h
e
l
l
 
=
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
;
 
 
 
 
 
 
 
 
l
e
t
 
g
u
i
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
g
u
i
(
)
;
 
 
 
 
 
 
 
 
i
f
 
p
a
g
e
:
:
p
o
i
n
t
e
r
_
h
e
l
d
(
g
u
i
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
a
p
s
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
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
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
r
o
o
t
_
i
n
(
p
a
g
e
:
:
D
I
A
L
O
G
)
;
 
 
 
 
 
 
 
 
l
e
t
 
t
a
r
g
e
t
 
=
 
p
a
g
e
:
:
h
o
v
e
r
_
t
a
r
g
e
t
(
g
u
i
,
 
r
o
o
t
,
 
s
h
e
l
l
,
 
m
a
p
s
,
 
x
,
 
y
)
;
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
t
a
r
g
e
t
.
a
n
d
_
t
h
e
n
(
|
t
a
r
g
e
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
s
t
a
t
u
s
_
h
e
l
p
_
k
e
y
_
f
o
r
_
h
o
v
e
r
_
w
i
t
h
_
c
a
t
a
l
o
g
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
a
r
g
e
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
s
h
e
l
l
.
c
o
u
n
t
r
y
_
c
a
t
a
l
o
g
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
r
e
v
i
e
w
 
=
 
t
a
r
g
e
t
 
=
=
 
S
o
m
e
(
S
k
i
r
m
i
s
h
H
o
v
e
r
T
a
r
g
e
t
:
:
M
a
p
P
r
e
v
i
e
w
0
x
4
6
8
)
;
 
 
 
 
 
 
 
 
l
e
t
 
t
e
x
t
 
=
 
S
e
l
f
:
:
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
,
 
k
e
y
,
 
p
r
e
v
i
e
w
)
;
 
 
 
 
 
 
 
 
i
f
 
(
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
s
t
a
t
i
c
s
)
.
h
o
v
e
r
(
&
t
e
x
t
,
 
I
n
s
t
a
n
t
:
:
n
o
w
(
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
s
t
a
t
u
s
 
l
i
n
e
'
s
 
t
e
x
t
 
f
o
r
 
h
e
l
p
 
`
k
e
y
`
;
 
o
v
e
r
 
a
 
m
a
p
 
`
p
r
e
v
i
e
w
`
 
i
t
 
s
a
y
s
 
 
 
 
/
/
/
 
t
h
a
t
 
a
 
p
r
e
s
s
 
e
n
l
a
r
g
e
s
 
i
t
.
 
 
 
 
f
n
 
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
k
e
y
:
 
O
p
t
i
o
n
<
&
s
t
r
>
,
 
p
r
e
v
i
e
w
:
 
b
o
o
l
)
 
-
>
 
S
t
r
i
n
g
 
{
 
 
 
 
 
 
 
 
l
e
t
 
t
e
x
t
 
=
 
k
e
y
.
m
a
p
(
|
k
e
y
|
 
s
t
a
t
e
.
c
s
f
_
l
a
b
e
l
(
k
e
y
,
 
"
"
)
)
.
u
n
w
r
a
p
_
o
r
_
d
e
f
a
u
l
t
(
)
;
 
 
 
 
 
 
 
 
m
a
t
c
h
 
p
r
e
v
i
e
w
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
 
=
>
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
p
r
e
v
i
e
w
_
z
o
o
m
:
:
b
o
x
_
h
e
l
p
(
s
t
a
t
e
,
 
t
e
x
t
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
 
=
>
 
t
e
x
t
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
c
h
i
l
d
'
s
 
m
o
u
s
e
 
m
o
v
e
 
w
r
i
t
e
s
 
i
t
s
 
h
e
l
p
;
 
o
v
e
r
 
t
h
e
 
b
a
c
k
g
r
o
u
n
d
 
t
h
e
 
l
a
s
t
 
 
 
 
/
/
/
 
t
e
x
t
 
s
t
a
y
s
 
(
`
0
x
6
B
`
 
h
a
s
 
n
o
 
c
l
e
a
r
i
n
g
 
h
i
t
 
t
e
s
t
)
.
 
O
v
e
r
 
a
 
g
a
m
e
-
t
y
p
e
 
r
o
w
 
t
h
e
 
 
 
 
/
/
/
 
h
e
l
p
 
i
s
 
t
h
e
 
m
o
d
e
'
s
 
d
e
s
c
r
i
p
t
i
o
n
 
(
`
0
x
4
E
9
`
,
 
`
0
x
0
0
5
E
6
E
4
4
`
)
.
 
 
 
 
f
n
 
u
p
d
a
t
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
_
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
C
h
o
o
s
e
M
a
p
H
o
v
e
r
T
a
r
g
e
t
 
a
s
 
T
a
r
g
e
t
;
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
p
x
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
g
u
i
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
g
u
i
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
o
d
a
l
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
t
a
r
g
e
t
)
 
=
 
m
o
d
a
l
.
a
n
d
_
t
h
e
n
(
|
m
o
d
a
l
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
c
h
o
o
s
e
_
m
a
p
_
p
a
g
e
:
:
h
o
v
e
r
_
t
a
r
g
e
t
(
g
u
i
,
 
m
o
d
a
l
,
 
x
,
 
y
)
 
 
 
 
 
 
 
 
}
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
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
m
o
d
e
_
h
e
l
p
 
=
 
m
a
t
c
h
 
t
a
r
g
e
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
T
a
r
g
e
t
:
:
M
o
d
e
L
i
s
t
R
o
w
0
x
6
e
b
 
{
 
m
o
d
e
 
}
 
=
>
 
m
o
d
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
s
o
l
v
e
(
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
m
o
d
e
s
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
m
o
d
e
|
 
!
m
o
d
e
.
t
o
o
l
t
i
p
_
k
e
y
.
i
s
_
e
m
p
t
y
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
m
o
d
e
|
 
s
t
a
t
e
.
c
s
f
_
l
a
b
e
l
(
&
m
o
d
e
.
t
o
o
l
t
i
p
_
k
e
y
,
 
"
"
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
t
e
x
t
|
 
!
t
e
x
t
.
i
s
_
e
m
p
t
y
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
N
o
n
e
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
t
e
x
t
 
=
 
m
o
d
e
_
h
e
l
p
.
u
n
w
r
a
p
_
o
r
_
e
l
s
e
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
s
t
a
t
u
s
_
h
e
l
p
_
k
e
y
_
f
o
r
_
c
h
o
o
s
e
_
m
a
p
_
h
o
v
e
r
(
t
a
r
g
e
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
,
 
k
e
y
,
 
t
a
r
g
e
t
 
=
=
 
T
a
r
g
e
t
:
:
P
r
e
v
i
e
w
0
x
4
6
8
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
c
h
i
l
d
'
s
 
h
o
v
e
r
 
m
e
s
s
a
g
e
 
w
r
i
t
e
s
 
a
n
d
 
r
e
p
a
i
n
t
s
 
t
h
e
 
s
t
a
t
u
s
 
l
i
n
e
.
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
m
o
d
a
l
)
 
=
 
c
h
o
o
s
e
r
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
m
o
d
a
l
.
s
t
a
t
i
c
s
.
h
o
v
e
r
(
&
t
e
x
t
,
 
I
n
s
t
a
n
t
:
:
n
o
w
(
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
k
e
y
_
i
n
p
u
t
(
 
 
 
 
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
 
 
 
 
c
o
d
e
:
 
K
e
y
C
o
d
e
,
 
 
 
 
 
 
 
 
t
e
x
t
:
 
O
p
t
i
o
n
<
&
s
t
r
>
,
 
 
 
 
)
 
-
>
 
b
o
o
l
 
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
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
l
i
v
e
_
m
o
d
i
f
i
e
r
s
.
s
h
i
f
t
_
k
e
y
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
v
e
n
t
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
c
o
n
t
r
o
l
l
e
r
:
:
g
u
i
_
i
n
p
u
t
(
S
o
m
e
(
c
o
d
e
)
,
 
s
h
i
f
t
,
 
t
e
x
t
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
o
n
t
 
=
 
&
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
b
i
t
_
f
o
n
t
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
f
o
c
u
s
e
d
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
k
e
y
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
,
 
 
 
 
 
 
 
 
 
 
 
 
|
t
e
x
t
|
 
f
o
n
t
.
t
e
x
t
_
w
i
d
t
h
(
t
e
x
t
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
i
f
 
f
o
c
u
s
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
c
u
s
e
d
 
 
 
 
}
 
 
 
 
f
n
 
c
l
o
s
e
_
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
_
f
r
o
m
_
c
o
n
t
r
o
l
l
e
r
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
t
o
p
_
i
d
(
)
 
=
=
 
S
o
m
e
(
V
A
L
I
D
A
T
I
O
N
_
B
O
X
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
p
o
p
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
k
e
y
 
w
h
i
l
e
 
`
0
x
C
E
`
 
i
s
 
u
p
:
 
E
n
t
e
r
 
a
n
d
 
E
s
c
a
p
e
 
r
e
a
c
h
 
i
t
s
 
h
i
d
d
e
n
 
I
D
O
K
,
 
 
 
 
/
/
/
 
w
h
i
c
h
 
c
l
o
s
e
s
 
i
t
 
a
s
 
O
K
 
d
o
e
s
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
r
o
u
t
e
_
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
_
k
e
y
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
c
o
d
e
:
 
K
e
y
C
o
d
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
s
h
e
l
l
_
b
o
x
)
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
.
c
l
o
n
e
(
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
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
k
e
y
)
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
c
o
n
t
r
o
l
l
e
r
:
:
g
u
i
_
k
e
y
(
c
o
d
e
,
 
f
a
l
s
e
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
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
(
w
,
 
h
)
 
=
 
(
s
t
a
t
e
.
r
e
n
d
e
r
_
w
i
d
t
h
(
)
 
a
s
 
i
3
2
,
 
s
t
a
t
e
.
r
e
n
d
e
r
_
h
e
i
g
h
t
(
)
 
a
s
 
i
3
2
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
t
s
 
=
 
s
h
e
l
l
_
b
o
x
.
p
a
r
t
s
(
w
,
 
h
,
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
g
e
o
m
:
:
R
E
T
A
I
L
_
S
C
A
L
E
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
s
u
r
e
_
a
c
t
i
v
e
(
V
A
L
I
D
A
T
I
O
N
_
B
O
X
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
v
e
n
t
 
=
 
v
e
r
a
2
0
k
_
g
u
i
:
:
I
n
p
u
t
E
v
e
n
t
:
:
K
e
y
(
k
e
y
)
;
 
 
 
 
 
 
 
 
i
f
 
S
e
l
f
:
:
s
h
e
l
l
_
b
o
x
_
i
n
p
u
t
(
s
t
a
t
e
,
 
&
s
h
e
l
l
_
b
o
x
,
 
&
p
a
r
t
s
,
 
e
v
e
n
t
)
.
i
s
_
n
o
n
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
l
o
s
e
_
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
_
f
r
o
m
_
c
o
n
t
r
o
l
l
e
r
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
p
r
e
s
s
 
o
r
 
r
e
l
e
a
s
e
 
w
h
i
l
e
 
`
0
x
C
E
`
 
i
s
 
u
p
:
 
i
t
s
 
o
w
n
e
r
-
d
r
a
w
 
O
K
 
p
l
a
y
s
 
 
 
 
/
/
/
 
G
U
I
M
a
i
n
B
u
t
t
o
n
S
o
u
n
d
 
o
n
 
t
h
e
 
p
r
e
s
s
 
(
`
0
x
0
0
6
1
2
B
7
0
`
 
v
i
a
 
t
h
e
 
m
e
s
s
a
g
e
 
b
o
x
 
 
 
 
/
/
/
 
`
0
x
0
0
5
D
3
4
9
0
`
)
 
a
n
d
 
c
l
o
s
e
s
 
t
h
e
 
b
o
x
 
o
n
 
i
t
s
 
r
e
l
e
a
s
e
.
 
 
 
 
f
n
 
r
o
u
t
e
_
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
_
m
o
u
s
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
d
o
w
n
:
 
b
o
o
l
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
m
o
d
a
l
:
:
c
o
n
t
r
o
l
:
:
O
K
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
s
h
e
l
l
_
b
o
x
)
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
.
c
l
o
n
e
(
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
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
(
w
,
 
h
)
 
=
 
(
s
t
a
t
e
.
r
e
n
d
e
r
_
w
i
d
t
h
(
)
 
a
s
 
i
3
2
,
 
s
t
a
t
e
.
r
e
n
d
e
r
_
h
e
i
g
h
t
(
)
 
a
s
 
i
3
2
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
t
s
 
=
 
s
h
e
l
l
_
b
o
x
.
p
a
r
t
s
(
w
,
 
h
,
 
c
r
a
t
e
:
:
u
i
:
:
s
h
e
l
l
:
:
g
e
o
m
:
:
R
E
T
A
I
L
_
S
C
A
L
E
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
s
u
r
e
_
a
c
t
i
v
e
(
s
h
e
l
l
_
b
o
x
.
d
i
a
l
o
g
)
;
 
 
 
 
 
 
 
 
i
f
 
S
e
l
f
:
:
s
h
e
l
l
_
b
o
x
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
&
s
h
e
l
l
_
b
o
x
,
 
&
p
a
r
t
s
,
 
S
o
m
e
(
d
o
w
n
)
)
 
=
=
 
S
o
m
e
(
O
K
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
l
o
s
e
_
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
_
f
r
o
m
_
c
o
n
t
r
o
l
l
e
r
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
`
0
x
1
0
2
`
'
s
 
w
i
d
g
e
t
s
 
u
n
d
e
r
 
t
h
e
 
s
h
e
l
l
 
c
o
n
t
r
o
l
l
e
r
,
 
b
u
i
l
t
 
o
n
c
e
 
p
e
r
 
v
i
s
i
t
 
a
n
d
 
 
 
 
/
/
/
 
s
h
o
w
i
n
g
 
t
h
e
 
s
e
s
s
i
o
n
;
 
t
h
e
i
r
 
r
o
o
t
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
y
n
c
_
s
k
i
r
m
i
s
h
_
p
a
g
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
O
p
t
i
o
n
<
v
e
r
a
2
0
k
_
g
u
i
:
:
N
o
d
e
I
d
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
s
k
i
r
m
i
s
h
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
b
e
l
s
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
r
e
n
d
e
r
:
:
s
k
i
r
m
i
s
h
_
l
a
b
e
l
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
s
y
n
c
_
p
a
g
e
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
&
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
y
o
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
b
e
l
s
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
p
o
i
n
t
e
r
 
o
n
 
`
0
x
1
0
2
`
'
s
 
w
i
d
g
e
t
s
:
 
t
h
e
 
s
e
s
s
i
o
n
 
t
a
k
e
s
 
t
h
e
i
r
 
e
v
e
n
t
s
,
 
t
h
e
i
r
 
 
 
 
/
/
/
 
c
u
e
s
 
p
l
a
y
 
a
n
d
 
a
n
 
a
c
t
i
v
a
t
e
d
 
b
u
t
t
o
n
 
a
c
t
s
.
 
 
 
 
f
n
 
s
k
i
r
m
i
s
h
_
p
a
g
e
_
p
o
i
n
t
e
r
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
a
t
:
 
P
o
i
n
t
e
r
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
s
k
i
r
m
i
s
h
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
b
e
l
s
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
r
e
n
d
e
r
:
:
s
k
i
r
m
i
s
h
_
l
a
b
e
l
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
p
x
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
l
e
t
 
(
c
u
e
s
,
 
a
c
t
i
o
n
)
 
=
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
p
o
i
n
t
e
r
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
y
o
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
b
e
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
a
t
,
 
 
 
 
 
 
 
 
 
 
 
 
x
,
 
 
 
 
 
 
 
 
 
 
 
 
y
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
p
l
a
y
_
c
u
e
s
(
s
t
a
t
e
,
 
c
u
e
s
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
p
i
c
k
 
f
r
o
m
 
Q
u
i
c
k
 
T
e
a
m
 
S
e
t
u
p
 
o
r
 
B
u
l
k
 
S
e
a
t
 
A
c
t
i
o
n
s
 
a
c
t
s
 
o
n
 
t
h
e
 
r
o
w
s
.
 
 
 
 
 
 
 
 
S
e
l
f
:
:
r
u
n
_
s
k
i
r
m
i
s
h
_
m
e
n
u
_
p
i
c
k
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
.
r
e
q
u
e
s
t
_
r
e
d
r
a
w
(
)
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
a
c
t
i
o
n
)
 
=
 
a
c
t
i
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
a
c
t
i
o
n
(
s
t
a
t
e
,
 
a
c
t
i
o
n
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
t
h
e
 
p
a
g
e
'
s
 
w
i
d
g
e
t
s
 
h
a
v
e
 
a
 
l
i
s
t
 
o
p
e
n
.
 
 
 
 
f
n
 
s
k
i
r
m
i
s
h
_
l
i
s
t
_
o
p
e
n
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
t
o
p
_
i
d
(
)
 
=
=
 
S
o
m
e
(
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
D
I
A
L
O
G
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
g
u
i
(
)
.
p
o
p
u
p
(
)
.
i
s
_
s
o
m
e
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
C
l
o
s
e
s
 
t
h
e
 
p
a
g
e
'
s
 
o
p
e
n
 
l
i
s
t
,
 
w
i
t
h
o
u
t
 
a
 
c
u
e
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
c
l
o
s
e
_
s
k
i
r
m
i
s
h
_
l
i
s
t
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
l
i
s
t
_
o
p
e
n
(
s
t
a
t
e
)
 
&
&
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
g
u
i
_
m
u
t
(
)
.
c
l
o
s
e
_
p
o
p
u
p
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
d
i
a
l
o
g
 
o
n
 
t
o
p
 
o
f
 
t
h
e
 
S
k
i
r
m
i
s
h
 
s
t
a
c
k
 
w
h
e
n
 
i
t
 
i
s
 
n
o
t
 
`
0
x
1
0
2
`
.
 
 
 
 
f
n
 
s
k
i
r
m
i
s
h
_
p
a
g
e
_
c
o
v
e
r
e
d
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
a
t
:
 
P
o
i
n
t
e
r
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
d
o
w
n
 
=
 
m
a
t
c
h
 
a
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
P
o
i
n
t
e
r
:
:
M
o
v
e
 
=
>
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
t
 
=
>
 
S
o
m
e
(
a
t
 
=
=
 
P
o
i
n
t
e
r
:
:
D
o
w
n
)
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
m
a
t
c
h
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
.
t
o
p
_
d
i
a
l
o
g
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
S
k
i
r
m
i
s
h
S
h
e
l
l
D
i
a
l
o
g
:
:
S
k
i
r
m
i
s
h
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
 
S
e
l
f
:
:
r
o
u
t
e
_
g
a
m
e
_
o
p
t
i
o
n
s
_
m
o
u
s
e
(
s
t
a
t
e
,
 
a
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
S
k
i
r
m
i
s
h
S
h
e
l
l
D
i
a
l
o
g
:
:
S
e
e
d
B
r
o
w
s
e
r
)
 
=
>
 
m
a
t
c
h
 
d
o
w
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
d
o
w
n
)
 
=
>
 
_
 
=
 
S
e
l
f
:
:
s
a
v
e
d
_
s
e
e
d
_
b
r
o
w
s
e
r
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
S
o
m
e
(
d
o
w
n
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
S
e
l
f
:
:
u
p
d
a
t
e
_
s
a
v
e
d
_
s
e
e
d
_
b
r
o
w
s
e
r
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
t
r
u
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
S
k
i
r
m
i
s
h
S
h
e
l
l
D
i
a
l
o
g
:
:
S
e
t
u
p
s
)
 
=
>
 
m
a
t
c
h
 
d
o
w
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
d
o
w
n
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
s
e
t
u
p
s
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
S
o
m
e
(
d
o
w
n
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
d
o
w
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
u
p
d
a
t
e
_
s
k
i
r
m
i
s
h
_
s
e
t
u
p
s
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
S
e
l
f
:
:
u
p
d
a
t
e
_
s
k
i
r
m
i
s
h
_
s
e
t
u
p
s
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
t
r
u
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
S
k
i
r
m
i
s
h
S
h
e
l
l
D
i
a
l
o
g
:
:
R
a
n
d
o
m
M
a
p
)
 
=
>
 
m
a
t
c
h
 
d
o
w
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
t
r
u
e
)
 
=
>
 
_
 
=
 
S
e
l
f
:
:
h
a
n
d
l
e
_
r
a
n
d
o
m
_
m
a
p
_
s
e
t
u
p
_
m
o
u
s
e
_
d
o
w
n
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
f
a
l
s
e
)
 
=
>
 
_
 
=
 
S
e
l
f
:
:
h
a
n
d
l
e
_
r
a
n
d
o
m
_
m
a
p
_
s
e
t
u
p
_
m
o
u
s
e
_
u
p
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
S
e
l
f
:
:
h
a
n
d
l
e
_
r
a
n
d
o
m
_
m
a
p
_
s
e
t
u
p
_
m
o
u
s
e
_
m
o
v
e
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
S
k
i
r
m
i
s
h
S
h
e
l
l
D
i
a
l
o
g
:
:
C
h
o
o
s
e
M
a
p
)
 
=
>
 
m
a
t
c
h
 
d
o
w
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
t
r
u
e
)
 
=
>
 
_
 
=
 
S
e
l
f
:
:
h
a
n
d
l
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
_
m
o
u
s
e
_
d
o
w
n
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
f
a
l
s
e
)
 
=
>
 
_
 
=
 
S
e
l
f
:
:
h
a
n
d
l
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
_
m
o
u
s
e
_
u
p
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
M
o
v
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
u
p
d
a
t
e
_
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
_
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
{
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
m
o
u
s
e
_
d
o
w
n
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
/
/
 
A
 
m
e
s
s
a
g
e
 
b
o
x
 
r
u
n
s
 
o
v
e
r
 
t
h
e
 
d
i
a
l
o
g
s
;
 
e
l
s
e
 
t
h
e
 
d
i
a
l
o
g
 
o
n
 
t
o
p
.
 
 
 
 
 
 
 
 
i
f
 
S
e
l
f
:
:
r
o
u
t
e
_
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
_
m
o
u
s
e
(
s
t
a
t
e
,
 
t
r
u
e
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
S
e
l
f
:
:
h
a
n
d
l
e
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
m
o
u
s
e
_
d
o
w
n
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
p
a
g
e
_
c
o
v
e
r
e
d
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
D
o
w
n
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
p
x
(
)
;
 
 
 
 
 
 
 
 
i
f
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
o
v
e
r
_
n
a
m
e
(
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
x
,
 
y
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
n
a
m
e
 
b
o
x
 
t
a
k
e
s
 
t
h
e
 
p
r
e
s
s
 
e
v
e
n
 
o
v
e
r
 
a
n
 
o
p
e
n
 
l
i
s
t
,
 
w
h
i
c
h
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
l
o
s
e
s
 
w
i
t
h
o
u
t
 
i
t
s
 
c
u
e
;
 
t
h
e
 
p
r
e
s
s
 
s
e
l
e
c
t
s
 
t
h
e
 
n
a
m
e
.
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
c
l
o
s
e
_
s
k
i
r
m
i
s
h
_
l
i
s
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
p
a
g
e
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
D
o
w
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
o
n
t
 
=
 
&
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
b
i
t
_
f
o
n
t
;
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
s
c
r
o
l
l
_
p
l
a
y
e
r
_
n
a
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
t
e
x
t
|
 
f
o
n
t
.
t
e
x
t
_
w
i
d
t
h
(
t
e
x
t
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
o
v
e
r
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
p
r
e
v
i
e
w
_
z
o
o
m
:
:
o
v
e
r
_
b
o
x
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
D
I
A
L
O
G
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
z
o
o
m
 
=
 
o
v
e
r
 
&
&
 
!
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
l
i
s
t
_
o
p
e
n
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
w
i
d
g
e
t
s
 
t
a
k
e
 
t
h
e
 
p
r
e
s
s
 
(
t
h
e
 
n
a
m
e
 
b
o
x
 
l
o
s
e
s
 
t
h
e
 
f
o
c
u
s
 
t
o
 
i
t
)
;
 
 
 
 
 
 
 
 
/
/
 
o
n
 
t
h
e
 
p
r
e
v
i
e
w
 
i
t
 
t
a
k
e
s
 
n
o
t
h
i
n
g
 
a
n
d
 
e
n
l
a
r
g
e
s
 
t
h
e
 
p
i
c
t
u
r
e
.
 
 
 
 
 
 
 
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
p
a
g
e
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
D
o
w
n
)
;
 
 
 
 
 
 
 
 
i
f
 
z
o
o
m
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
p
r
e
v
i
e
w
_
z
o
o
m
:
:
p
r
e
s
s
_
o
n
_
b
o
x
(
s
t
a
t
e
,
 
t
r
u
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
m
o
u
s
e
_
u
p
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
i
f
 
S
e
l
f
:
:
r
o
u
t
e
_
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
_
m
o
u
s
e
(
s
t
a
t
e
,
 
f
a
l
s
e
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
S
e
l
f
:
:
h
a
n
d
l
e
_
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
m
o
u
s
e
_
u
p
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
p
a
g
e
_
c
o
v
e
r
e
d
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
U
p
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
A
 
r
e
l
e
a
s
e
 
a
f
t
e
r
 
a
 
t
r
a
c
k
b
a
r
 
o
r
 
s
c
r
o
l
l
b
a
r
 
p
r
e
s
s
 
g
o
e
s
 
t
o
 
t
h
a
t
 
c
o
n
t
r
o
l
,
 
 
 
 
 
 
 
 
/
/
 
w
h
i
c
h
 
h
o
l
d
s
 
t
h
e
 
m
o
u
s
e
;
 
f
r
e
e
i
n
g
 
i
t
 
l
e
t
s
 
t
h
e
 
d
i
a
l
o
g
'
s
 
h
i
t
 
t
e
s
t
 
r
u
n
 
 
 
 
 
 
 
 
/
/
 
a
g
a
i
n
.
 
 
 
 
 
 
 
 
l
e
t
 
h
e
l
d
 
=
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
p
o
i
n
t
e
r
_
h
e
l
d
(
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
.
g
u
i
(
)
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
p
a
g
e
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
U
p
)
;
 
 
 
 
 
 
 
 
i
f
 
h
e
l
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
p
x
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
u
p
d
a
t
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
,
 
x
,
 
y
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
m
o
u
s
e
_
m
o
v
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
i
f
 
S
e
l
f
:
:
c
h
o
o
s
e
_
m
a
p
_
p
r
o
m
p
t
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
p
a
g
e
_
c
o
v
e
r
e
d
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
M
o
v
e
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
U
n
d
e
r
 
t
h
e
 
v
a
l
i
d
a
t
i
o
n
 
b
o
x
 
t
h
e
 
p
a
g
e
 
t
a
k
e
s
 
n
o
 
m
o
v
e
 
a
n
d
 
t
h
e
 
s
t
a
t
u
s
 
 
 
 
 
 
 
 
/
/
 
l
i
n
e
 
c
l
e
a
r
s
.
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
o
n
t
e
n
d
 
 
 
 
 
 
 
 
 
 
 
 
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
s
k
i
r
m
i
s
h
_
p
a
g
e
_
p
o
i
n
t
e
r
(
s
t
a
t
e
,
 
P
o
i
n
t
e
r
:
:
M
o
v
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
p
x
(
)
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
u
p
d
a
t
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
u
s
_
h
e
l
p
(
s
t
a
t
e
,
 
x
,
 
y
)
;
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
h
a
n
d
l
e
_
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
m
o
u
s
e
_
w
h
e
e
l
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
l
i
n
e
s
:
 
f
3
2
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
h
e
l
l
 
=
 
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
c
h
o
o
s
e
r
'
s
 
l
i
s
t
s
 
h
a
v
e
 
n
o
 
w
h
e
e
l
 
c
a
s
e
 
(
`
0
x
0
0
6
1
8
D
4
0
`
)
.
 
 
 
 
 
 
 
 
i
f
 
s
h
e
l
l
.
s
a
v
e
d
_
s
e
e
d
_
b
r
o
w
s
e
r
.
i
s
_
s
o
m
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
h
e
l
l
.
s
e
t
u
p
s
_
b
r
o
w
s
e
r
.
i
s
_
s
o
m
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
h
e
l
l
.
v
a
l
i
d
a
t
i
o
n
_
m
o
d
a
l
.
i
s
_
s
o
m
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
h
e
l
l
.
g
a
m
e
_
o
p
t
i
o
n
s
.
i
s
_
s
o
m
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
h
e
l
l
.
c
h
o
o
s
e
_
m
a
p
_
m
o
d
a
l
.
i
s
_
s
o
m
e
(
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
t
r
u
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
o
u
t
 
=
 
s
k
i
r
m
i
s
h
_
l
a
y
o
u
t
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
b
e
l
s
 
=
 
c
r
a
t
e
:
:
a
p
p
:
:
f
r
o
n
t
e
n
d
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
r
e
n
d
e
r
:
:
s
k
i
r
m
i
s
h
_
l
a
b
e
l
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
n
t
e
n
d
 
=
 
&
m
u
t
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
k
i
r
m
i
s
h
_
s
h
e
l
l
:
:
p
a
g
e
:
:
w
h
e
e
l
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
h
e
l
l
_
c
o
n
t
r
o
l
l
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
f
r
o
n
t
e
n
d
.
s
k
i
r
m
i
s
h
_
s
h
e
l
l
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
y
o
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
o
n
t
e
n
d
.
s
c
e
n
a
r
i
o
_
c
a
t
a
l
o
g
.
s
h
e
l
l
_
m
a
p
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
l
a
b
e
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
l
i
n
e
s
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
P
l
a
y
s
 
a
 
d
i
a
l
o
g
'
s
 
c
u
e
s
 
i
n
 
o
r
d
e
r
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
p
l
a
y
_
c
u
e
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
c
u
e
s
:
 
V
e
c
<
P
a
g
e
C
u
e
>
)
 
{
 
 
 
 
 
 
 
 
f
o
r
 
c
u
e
 
i
n
 
c
u
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
p
l
a
y
_
p
a
g
e
_
c
u
e
(
s
t
a
t
e
,
 
c
u
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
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
a
p
p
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
c
f
g
(
f
e
a
t
u
r
e
 
=
 
"
v
e
r
a
x
"
)
]
 
 
 
 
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
 
 
 
 
/
/
/
 
A
 
l
o
o
s
e
 
m
a
p
 
t
h
e
 
c
h
o
o
s
e
r
 
l
i
s
t
s
:
 
t
h
e
 
r
e
t
a
i
l
 
`
.
y
r
m
`
 
b
r
a
n
c
h
 
r
e
a
d
s
 
 
 
 
/
/
/
 
`
[
B
a
s
i
c
]
 
N
a
m
e
=
`
 
f
r
o
m
 
t
h
e
 
f
i
l
e
 
i
t
s
e
l
f
.
 
 
 
 
f
n
 
w
r
i
t
e
_
l
o
o
s
e
_
m
a
p
(
d
i
r
:
 
&
s
t
d
:
:
p
a
t
h
:
:
P
a
t
h
,
 
f
i
l
e
_
n
a
m
e
:
 
&
s
t
r
,
 
d
i
s
p
l
a
y
_
n
a
m
e
:
 
&
s
t
r
)
 
{
 
 
 
 
 
 
 
 
s
t
d
:
:
f
s
:
:
w
r
i
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
d
i
r
.
j
o
i
n
(
f
i
l
e
_
n
a
m
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
m
a
t
!
(
"
[
B
a
s
i
c
]
\
n
N
a
m
e
=
{
d
i
s
p
l
a
y
_
n
a
m
e
}
\
n
G
a
m
e
M
o
d
e
=
s
t
a
n
d
a
r
d
\
n
"
)
,
 
 
 
 
 
 
 
 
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
w
r
i
t
e
 
l
o
o
s
e
 
m
a
p
"
)
;
 
 
 
 
}
    /// The Skirmish map hot reload follows the game's own data, not the
    /// build: a retail ruleset leaves it off, and a ruleset holding VeraX's
    /// own key turns it on.
    #[test]
    fn the_map_reload_follows_the_games_own_data() {
        use crate::rules::ini_parser::IniFile;
        use crate::rules::ruleset::RuleSet;

        let rules = |ini: &str| RuleSet::from_ini(&IniFile::from_str(ini)).expect("a ruleset");
        let retail = rules("[General]\nBuildSpeed=.7\n");
        let verax = rules("[VeraX]\nEnabled=1\n");
        assert!(!App::verax_map_reload(Some(&retail), false));
        assert!(App::verax_map_reload(Some(&verax), false));
        assert!(
            !App::verax_map_reload(Some(&verax), true),
            "a network lobby keeps its launch snapshot"
        );
        assert!(!App::verax_map_reload(None, false));
    }

 
 
 
 
f
n
 
s
y
n
t
h
e
t
i
c
_
r
e
c
o
r
d
(
f
i
l
e
_
n
a
m
e
:
 
&
s
t
r
)
 
-
>
 
c
r
a
t
e
:
:
m
a
p
:
:
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
s
:
:
S
k
i
r
m
i
s
h
S
c
e
n
a
r
i
o
R
e
c
o
r
d
 
{
 
 
 
 
 
 
 
 
l
e
t
 
i
n
i
 
=
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
r
u
l
e
s
:
:
i
n
i
_
p
a
r
s
e
r
:
:
I
n
i
F
i
l
e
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
&
f
o
r
m
a
t
!
(
"
[
B
a
s
i
c
]
\
n
N
a
m
e
=
{
f
i
l
e
_
n
a
m
e
}
\
n
"
)
)
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
m
a
p
:
:
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
s
:
:
S
k
i
r
m
i
s
h
S
c
e
n
a
r
i
o
R
e
c
o
r
d
:
:
c
o
n
c
r
e
t
e
_
f
r
o
m
_
i
n
i
(
 
 
 
 
 
 
 
 
 
 
 
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
m
a
p
:
:
s
k
i
r
m
i
s
h
_
s
c
e
n
a
r
i
o
s
:
:
S
k
i
r
m
i
s
h
S
c
e
n
a
r
i
o
S
o
u
r
c
e
:
:
L
o
o
s
e
M
a
p
(
f
i
l
e
_
n
a
m
e
.
t
o
_
s
t
r
i
n
g
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
i
l
e
_
n
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
i
n
i
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
V
e
r
a
X
 
m
a
p
 
h
o
t
 
r
e
l
o
a
d
:
 
t
h
e
 
a
p
p
 
r
e
s
c
a
n
s
 
t
h
e
 
s
a
m
e
 
p
r
o
c
e
s
s
 
m
a
n
a
g
e
r
 
w
h
e
n
 
t
h
e
 
 
 
 
/
/
/
 
c
h
o
o
s
e
r
 
o
p
e
n
s
,
 
s
o
 
a
 
m
a
p
 
c
o
p
i
e
d
 
a
f
t
e
r
 
l
a
u
n
c
h
 
m
u
s
t
 
a
p
p
e
a
r
 
w
i
t
h
o
u
t
 
a
 
 
 
 
/
/
/
 
r
e
s
t
a
r
t
 
a
n
d
 
w
i
t
h
o
u
t
 
d
u
p
l
i
c
a
t
i
n
g
 
t
h
e
 
r
o
w
s
 
a
l
r
e
a
d
y
 
l
i
s
t
e
d
.
 
 
 
 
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
s
c
a
n
_
l
i
s
t
s
_
a
_
m
a
p
_
c
o
p
i
e
d
_
a
f
t
e
r
_
l
a
u
n
c
h
_
w
i
t
h
o
u
t
_
d
u
p
l
i
c
a
t
i
n
g
_
r
o
w
s
(
)
 
{
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
a
s
s
e
t
s
:
:
a
s
s
e
t
_
m
a
n
a
g
e
r
:
:
t
e
s
t
_
s
u
p
p
o
r
t
:
:
a
u
d
i
o
_
t
e
s
t
_
i
n
s
t
a
l
l
;
 
 
 
 
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
a
s
s
e
t
s
:
:
a
s
s
e
t
_
m
a
n
a
g
e
r
:
:
{
A
s
s
e
t
M
a
n
a
g
e
r
,
 
M
e
d
i
a
A
r
c
h
i
v
e
M
o
d
e
}
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
s
t
a
l
l
 
=
 
a
u
d
i
o
_
t
e
s
t
_
i
n
s
t
a
l
l
(
"
v
e
r
a
x
-
m
a
p
-
r
e
l
o
a
d
"
)
;
 
 
 
 
 
 
 
 
w
r
i
t
e
_
l
o
o
s
e
_
m
a
p
(
i
n
s
t
a
l
l
.
p
a
t
h
(
)
,
 
"
A
L
P
H
A
.
Y
R
M
"
,
 
"
A
l
p
h
a
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
a
s
s
e
t
s
 
=
 
A
s
s
e
t
M
a
n
a
g
e
r
:
:
n
e
w
(
i
n
s
t
a
l
l
.
p
a
t
h
(
)
,
 
M
e
d
i
a
A
r
c
h
i
v
e
M
o
d
e
:
:
S
T
O
C
K
_
D
I
G
I
T
A
L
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
s
y
n
t
h
e
t
i
c
 
i
n
s
t
a
l
l
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
u
n
c
h
 
=
 
 
 
 
 
 
 
 
 
 
 
 
A
p
p
:
:
s
c
a
n
_
s
k
i
r
m
i
s
h
_
r
e
c
o
r
d
s
(
i
n
s
t
a
l
l
.
p
a
t
h
(
)
,
 
&
m
u
t
 
a
s
s
e
t
s
,
 
N
o
n
e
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
l
a
u
n
c
h
 
s
c
a
n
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
 
 
 
 
 
 
 
 
 
 
 
 
l
a
u
n
c
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
r
e
c
o
r
d
|
 
r
e
c
o
r
d
.
f
i
l
e
_
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
"
A
L
P
H
A
.
Y
R
M
"
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
u
n
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
1
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
w
r
i
t
e
_
l
o
o
s
e
_
m
a
p
(
i
n
s
t
a
l
l
.
p
a
t
h
(
)
,
 
"
B
R
A
V
O
.
Y
R
M
"
,
 
"
B
r
a
v
o
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
l
o
a
d
e
d
 
=
 
A
p
p
:
:
s
c
a
n
_
s
k
i
r
m
i
s
h
_
r
e
c
o
r
d
s
(
i
n
s
t
a
l
l
.
p
a
t
h
(
)
,
 
&
m
u
t
 
a
s
s
e
t
s
,
 
N
o
n
e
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
r
e
s
c
a
n
 
t
h
r
o
u
g
h
 
t
h
e
 
s
a
m
e
 
m
a
n
a
g
e
r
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
 
 
 
 
 
 
 
 
 
 
 
 
r
e
l
o
a
d
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
r
e
c
o
r
d
|
 
r
e
c
o
r
d
.
f
i
l
e
_
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
"
A
L
P
H
A
.
Y
R
M
"
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
u
n
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
"
r
e
s
c
a
n
n
i
n
g
 
m
u
s
t
 
n
o
t
 
d
u
p
l
i
c
a
t
e
 
t
h
e
 
l
a
u
n
c
h
 
r
o
w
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
 
 
 
 
 
 
 
 
 
 
 
 
r
e
l
o
a
d
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
r
e
c
o
r
d
|
 
r
e
c
o
r
d
.
f
i
l
e
_
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
"
B
R
A
V
O
.
Y
R
M
"
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
u
n
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
"
t
h
e
 
c
o
p
i
e
d
 
m
a
p
 
i
s
 
l
i
s
t
e
d
 
w
i
t
h
o
u
t
 
r
e
s
t
a
r
t
i
n
g
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
c
h
o
o
s
e
r
'
s
 
s
e
l
e
c
t
i
o
n
 
i
s
 
a
 
l
i
s
t
 
i
n
d
e
x
;
 
t
h
e
 
r
e
s
c
a
n
 
m
a
y
 
m
o
v
e
 
i
t
,
 
s
o
 
t
h
e
 
 
 
 
/
/
/
 
s
e
l
e
c
t
e
d
 
f
i
l
e
 
n
a
m
e
 
m
u
s
t
 
w
i
n
 
o
v
e
r
 
t
h
e
 
s
t
a
l
e
 
i
n
d
e
x
.
 
 
 
 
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
e
l
e
c
t
i
o
n
_
f
o
l
l
o
w
s
_
t
h
e
_
f
i
l
e
_
n
o
t
_
t
h
e
_
s
t
a
l
e
_
i
n
d
e
x
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
e
c
o
r
d
s
 
=
 
[
 
 
 
 
 
 
 
 
 
 
 
 
s
y
n
t
h
e
t
i
c
_
r
e
c
o
r
d
(
"
A
L
P
H
A
.
Y
R
M
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
y
n
t
h
e
t
i
c
_
r
e
c
o
r
d
(
"
B
R
A
V
O
.
Y
R
M
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
y
n
t
h
e
t
i
c
_
r
e
c
o
r
d
(
"
C
H
A
R
L
I
E
.
Y
R
M
"
)
,
 
 
 
 
 
 
 
 
]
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
 
 
 
 
 
 
 
 
 
 
 
 
A
p
p
:
:
r
e
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
S
o
m
e
(
"
C
H
A
R
L
I
E
.
Y
R
M
"
)
,
 
S
o
m
e
(
0
)
,
 
&
r
e
c
o
r
d
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
2
)
 
 
 
 
 
 
 
 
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
A
p
p
:
:
r
e
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
N
o
n
e
,
 
S
o
m
e
(
2
)
,
 
&
r
e
c
o
r
d
s
)
,
 
S
o
m
e
(
2
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
h
o
r
t
e
r
 
=
 
[
s
y
n
t
h
e
t
i
c
_
r
e
c
o
r
d
(
"
A
L
P
H
A
.
Y
R
M
"
)
,
 
s
y
n
t
h
e
t
i
c
_
r
e
c
o
r
d
(
"
B
R
A
V
O
.
Y
R
M
"
)
]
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
 
 
 
 
 
 
 
 
 
 
 
 
A
p
p
:
:
r
e
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
S
o
m
e
(
"
C
H
A
R
L
I
E
.
Y
R
M
"
)
,
 
S
o
m
e
(
2
)
,
 
&
s
h
o
r
t
e
r
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
1
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
a
 
r
e
m
o
v
e
d
 
m
a
p
 
f
a
l
l
s
 
b
a
c
k
 
t
o
 
a
 
s
u
r
v
i
v
i
n
g
 
i
n
d
e
x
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
 
 
 
 
 
 
 
 
 
 
 
 
A
p
p
:
:
r
e
m
a
p
_
r
e
c
o
r
d
_
i
n
d
e
x
(
S
o
m
e
(
"
B
R
A
V
O
.
Y
R
M
"
)
,
 
S
o
m
e
(
0
)
,
 
&
[
]
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
}