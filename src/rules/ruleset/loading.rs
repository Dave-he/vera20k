/
/
!
 
B
u
i
l
d
i
n
g
 
a
 
`
R
u
l
e
S
e
t
`
:
 
p
r
o
j
e
c
t
i
n
g
 
p
r
o
c
e
s
s
e
d
 
r
u
l
e
s
 
l
a
y
e
r
s
 
(
a
n
d
 
I
N
I
 
t
e
s
t
/
/
!
 
f
i
x
t
u
r
e
s
)
 
i
n
t
o
 
t
h
e
 
t
y
p
e
d
 
r
e
g
i
s
t
r
i
e
s
,
 
b
i
n
d
i
n
g
 
t
y
p
e
 
s
o
u
n
d
 
a
n
d
 
E
V
A
/
/
!
 
r
e
f
e
r
e
n
c
e
s
,
 
a
n
d
 
p
r
o
j
e
c
t
i
n
g
 
t
h
e
 
c
o
u
n
t
r
y
 
a
n
d
 
s
i
d
e
 
r
e
g
i
s
t
r
y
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
o
l
l
e
c
t
i
o
n
s
:
:
{
B
T
r
e
e
M
a
p
,
 
H
a
s
h
M
a
p
,
 
H
a
s
h
S
e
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
r
u
l
e
s
:
:
c
o
m
b
a
t
_
d
a
m
a
g
e
:
:
C
o
m
b
a
t
D
a
m
a
g
e
D
e
f
a
u
l
t
s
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
r
u
l
e
s
:
:
c
r
a
t
e
_
r
u
l
e
s
:
:
C
r
a
t
e
R
u
l
e
s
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
r
u
l
e
s
:
:
e
r
r
o
r
:
:
R
u
l
e
s
E
r
r
o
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
r
u
l
e
s
:
:
m
i
s
s
i
o
n
_
d
a
t
a
:
:
M
i
s
s
i
o
n
C
o
n
t
r
o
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
r
u
l
e
s
:
:
n
a
t
i
v
e
_
p
r
o
c
e
s
s
i
n
g
:
:
{
 
 
 
 
C
o
u
n
t
r
y
P
r
o
j
e
c
t
i
o
n
,
 
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
s
,
 
R
u
l
e
s
L
a
y
e
r
S
t
a
c
k
,
 
S
i
d
e
P
r
o
j
e
c
t
i
o
n
,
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
r
u
l
e
s
:
:
o
b
j
e
c
t
_
t
y
p
e
:
:
{
H
o
u
s
e
M
a
s
k
s
,
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
O
b
j
e
c
t
T
y
p
e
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
r
u
l
e
s
:
:
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
:
:
{
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
,
 
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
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
r
u
l
e
s
:
:
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
:
:
P
r
o
j
e
c
t
i
l
e
T
y
p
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
r
u
l
e
s
:
:
r
a
d
a
r
_
e
v
e
n
t
_
c
o
n
f
i
g
:
:
R
a
d
a
r
E
v
e
n
t
C
o
n
f
i
g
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
r
u
l
e
s
:
:
s
m
u
d
g
e
_
t
y
p
e
:
:
S
m
u
d
g
e
T
y
p
e
R
e
g
i
s
t
r
y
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
r
u
l
e
s
:
:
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
t
y
p
e
:
:
S
u
p
e
r
W
e
a
p
o
n
T
y
p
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
r
u
l
e
s
:
:
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
:
:
T
e
r
r
a
i
n
O
b
j
e
c
t
T
y
p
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
r
u
l
e
s
:
:
t
e
r
r
a
i
n
_
r
u
l
e
s
:
:
T
e
r
r
a
i
n
R
u
l
e
s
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
r
u
l
e
s
:
:
t
i
b
e
r
i
u
m
_
t
y
p
e
:
:
T
i
b
e
r
i
u
m
T
y
p
e
R
e
g
i
s
t
r
y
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
r
u
l
e
s
:
:
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
:
:
{
V
o
x
e
l
A
n
i
m
T
y
p
e
,
 
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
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
r
u
l
e
s
:
:
w
a
r
h
e
a
d
_
t
y
p
e
:
:
W
a
r
h
e
a
d
T
y
p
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
r
u
l
e
s
:
:
w
e
a
p
o
n
_
t
y
p
e
:
:
W
e
a
p
o
n
T
y
p
e
;
use crate::util::lookup_hash::{LookupMap, LookupSet};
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
 
 
 
 
A
I
_
B
A
S
E
_
S
P
A
C
I
N
G
_
L
I
M
I
T
,
 
B
r
i
d
g
e
R
u
l
e
s
,
 
C
a
t
e
g
o
r
y
I
n
d
e
x
,
 
C
o
u
n
t
r
y
I
d
x
,
 
C
o
u
n
t
r
y
R
u
l
e
s
,
 
E
l
e
v
a
t
i
o
n
M
o
d
e
l
,
 
 
 
 
G
a
r
r
i
s
o
n
R
u
l
e
s
,
 
G
e
n
e
r
a
l
R
u
l
e
s
,
 
P
r
o
d
u
c
t
i
o
n
R
u
l
e
s
,
 
P
r
o
j
e
c
t
i
l
e
H
a
n
d
l
e
,
 
R
a
d
i
a
t
i
o
n
R
u
l
e
s
,
 
R
u
l
e
S
e
t
,
 
 
 
 
S
i
d
e
I
d
x
,
 
S
o
u
n
d
R
e
f
e
r
e
n
c
e
S
o
u
r
c
e
,
 
T
Y
P
E
_
R
E
G
I
S
T
R
I
E
S
,
 
T
y
p
e
H
a
n
d
l
e
,
 
W
a
r
h
e
a
d
H
a
n
d
l
e
,
 
W
e
a
p
o
n
H
a
n
d
l
e
,
 
 
 
 
a
m
b
i
e
n
t
_
c
h
a
n
g
e
_
t
e
r
m
s
,
 
n
e
x
t
_
r
u
l
e
_
s
e
t
_
s
e
r
i
a
l
,
}
;
i
m
p
l
 
R
u
l
e
S
e
t
 
{
 
 
 
 
/
/
/
 
B
u
i
l
d
 
f
r
o
m
 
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
r
d
e
r
e
d
 
r
u
l
e
s
 
s
o
u
r
c
e
s
.
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
r
u
l
e
s
_
l
a
y
e
r
s
(
l
a
y
e
r
s
:
 
&
R
u
l
e
s
L
a
y
e
r
S
t
a
c
k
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
S
e
l
f
,
 
R
u
l
e
s
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
f
r
o
m
_
p
r
o
c
e
s
s
e
d
_
r
u
l
e
s
(
&
l
a
y
e
r
s
.
p
r
o
c
e
s
s
(
)
?
)
 
 
 
 
}
 
 
 
 
/
/
/
 
P
r
o
j
e
c
t
 
p
r
o
c
e
s
s
e
d
 
R
u
l
e
s
 
i
n
t
o
 
t
h
e
 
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
,
 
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
 
w
h
e
n
 
t
h
e
i
r
 
 
 
 
/
/
/
 
r
e
g
i
s
t
r
y
 
r
e
a
d
s
 
t
h
a
t
 
w
a
y
 
(
`
a
r
e
s
_
s
w
i
t
c
h
:
:
a
r
e
s
_
w
a
y
`
)
.
 
T
h
e
 
p
r
o
j
e
c
t
i
o
n
'
s
 
 
 
 
/
/
/
 
r
e
a
d
e
r
 
l
o
o
k
u
p
s
 
a
r
e
 
r
e
c
o
r
d
e
d
,
 
s
o
 
t
h
e
 
p
e
r
-
g
a
m
e
 
A
r
e
s
 
a
n
d
 
P
h
o
b
o
s
 
s
w
i
t
c
h
e
s
 
 
 
 
/
/
/
 
i
t
 
s
t
o
r
e
s
 
(
[
`
S
e
l
f
:
:
a
r
e
s
`
]
,
 
[
`
S
e
l
f
:
:
p
h
o
b
o
s
`
]
)
 
a
l
s
o
 
c
o
u
n
t
 
t
h
e
 
k
e
y
s
 
o
n
l
y
    /// these readers read.
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
p
r
o
c
e
s
s
e
d
_
r
u
l
e
s
(
p
r
o
c
e
s
s
e
d
:
 
&
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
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
S
e
l
f
,
 
R
u
l
e
s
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
 
_
a
r
e
s
_
w
a
y
 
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
a
r
e
s
_
s
w
i
t
c
h
:
:
r
e
a
d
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
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
n
a
t
i
v
e
_
r
e
g
i
s
t
r
y
_
s
t
a
t
e
(
)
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
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
r
u
l
e
s
,
 
r
e
a
d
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
r
e
c
o
r
d
(
|
|
 
S
e
l
f
:
:
p
r
o
j
e
c
t
(
p
r
o
c
e
s
s
e
d
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
?
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
r
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
i
n
p
u
t
s
(
)
.
d
e
c
i
d
e
(
&
r
e
a
d
s
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
r
e
s
_
k
e
p
t
_
o
f
f
 
=
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
i
n
p
u
t
s
(
)
.
k
e
p
t
_
o
f
f
(
&
r
e
a
d
s
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
p
h
o
b
o
s
 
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
p
h
o
b
o
s
_
s
w
i
t
c
h
:
:
d
e
c
i
d
e
(
&
r
e
a
d
s
)
;
 
 
 
 
 
 
 
 
r
u
l
e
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
 
=
 
p
r
o
c
e
s
s
e
d
.
n
a
t
i
v
e
_
r
e
g
i
s
t
r
y
_
s
t
a
t
e
(
)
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
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
p
p
l
y
_
r
a
2
(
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
r
a
2
_
l
a
u
n
c
h
:
:
e
n
a
b
l
e
d
(
)
)
;
 
 
 
 
 
 
 
 
O
k
(
r
u
l
e
s
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
c
o
r
d
 
w
h
e
t
h
e
r
 
t
h
i
s
 
g
a
m
e
 
p
l
a
y
s
 
R
A
2
 
M
o
d
e
,
 
w
i
t
h
 
w
h
a
t
 
e
a
c
h
 
t
y
p
e
 
k
e
e
p
s
 
o
f
 
 
 
 
/
/
/
 
t
h
a
t
 
a
n
s
w
e
r
 
(
[
`
O
b
j
e
c
t
T
y
p
e
:
:
o
c
c
u
p
a
n
t
s
_
f
i
r
e
`
]
)
.
 
T
h
e
 
a
n
s
w
e
r
'
s
 
o
n
e
 
w
r
i
t
e
r
.
 
 
 
 
f
n
 
a
p
p
l
y
_
r
a
2
(
&
m
u
t
 
s
e
l
f
,
 
r
a
2
:
 
b
o
o
l
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
a
2
 
=
 
r
a
2
;
 
 
 
 
 
 
 
 
f
o
r
 
o
b
j
e
c
t
 
i
n
 
&
m
u
t
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
r
a
2
_
o
c
c
u
p
y
_
f
i
r
e
 
=
 
r
a
2
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
s
t
-
o
n
l
y
:
 
p
l
a
y
 
t
h
i
s
 
g
a
m
e
 
i
n
 
R
A
2
 
M
o
d
e
,
 
o
r
 
n
o
t
,
 
a
s
 
a
 
l
o
a
d
 
w
o
u
l
d
 
d
e
c
i
d
e
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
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
e
t
_
r
a
2
_
f
o
r
_
t
e
s
t
(
&
m
u
t
 
s
e
l
f
,
 
r
a
2
:
 
b
o
o
l
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
a
p
p
l
y
_
r
a
2
(
r
a
2
)
;
 
 
 
 
}
    /// The handle of the object of `category` whose stored ID is exactly `id`.
    ///
    /// Registry construction keeps one slot per category and ASCII
    /// case-insensitive ID. Projection binds exact-case state only when its
    /// spelling matches the object stored in that slot.
    fn object_handle_by_id(&self, category: ObjectCategory, id: &str) -> Option<TypeHandle> {
        self.type_handle_in_category(category, id)
            .filter(|&handle| self.object_by_handle(handle).id == id)
    }

 
 
 
 
f
n
 
p
r
o
j
e
c
t
(
p
r
o
c
e
s
s
e
d
:
 
&
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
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
S
e
l
f
,
 
R
u
l
e
s
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
v
a
l
i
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
t
a
t
e
(
)
?
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
r
u
l
e
s
 
=
 
S
e
l
f
:
:
f
r
o
m
_
p
r
o
j
e
c
t
e
d
_
i
n
i
(
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
_
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
c
o
u
n
t
r
y
_
p
r
o
j
e
c
t
i
o
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
s
i
d
e
_
p
r
o
j
e
c
t
i
o
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
)
?
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
n
a
t
i
v
e
_
i
d
e
n
t
i
t
y
_
c
o
u
n
t
s
 
=
 
H
a
s
h
M
a
p
:
:
n
e
w
(
)
;
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
i
d
,
 
_
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
t
e
c
h
n
o
_
t
y
p
e
_
s
t
a
t
e
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
*
n
a
t
i
v
e
_
i
d
e
n
t
i
t
y
_
c
o
u
n
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
(
c
a
t
e
g
o
r
y
,
 
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
_
i
n
s
e
r
t
(
0
u
s
i
z
e
)
 
+
=
 
1
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
i
d
,
 
t
e
c
h
_
l
e
v
e
l
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
t
e
c
h
n
o
_
t
y
p
e
_
s
t
a
t
e
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
(
c
a
t
e
g
o
r
y
,
 
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
;
            let object = rules.object_handle_by_id(category, id);
 
 
 
 
 
 
 
 
 
 
 
 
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
o
b
j
e
c
t
)
 
=
 
o
b
j
e
c
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
e
c
h
n
o
T
y
p
e
+
6
3
4
 
i
s
 
r
e
t
a
i
n
e
d
 
t
y
p
e
d
 
s
t
a
t
e
,
 
n
o
t
 
a
 
m
e
r
g
e
d
 
I
N
I
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
e
f
a
u
l
t
:
 
r
e
a
c
h
e
d
 
R
e
a
d
I
N
I
7
1
4
5
7
0
 
a
n
d
 
o
u
t
g
o
i
n
g
1
0
6
 
h
a
n
d
o
f
f
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
E
q
u
a
l
 
t
r
u
n
c
a
t
e
d
 
s
t
o
r
e
d
 
I
D
s
 
s
h
a
r
e
 
o
n
e
 
p
r
o
j
e
c
t
e
d
 
o
b
j
e
c
t
,
 
w
h
i
c
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
l
a
s
t
 
s
u
c
h
 
m
e
m
b
e
r
'
s
 
b
o
d
y
 
b
u
i
l
t
;
 
i
t
s
 
v
a
l
u
e
 
i
s
 
w
r
i
t
t
e
n
 
l
a
s
t
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
o
b
j
e
c
t
.
0
 
a
s
 
u
s
i
z
e
]
.
t
e
c
h
_
l
e
v
e
l
 
=
 
t
e
c
h
_
l
e
v
e
l
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
h
a
n
d
l
e
 
=
 
o
b
j
e
c
t
.
f
i
l
t
e
r
(
|
_
|
 
n
a
t
i
v
e
_
i
d
e
n
t
i
t
y
_
c
o
u
n
t
s
[
&
k
e
y
]
 
=
=
 
1
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
t
i
v
e
_
t
e
c
h
n
o
_
t
y
p
e
_
o
r
d
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
u
s
h
(
(
c
a
t
e
g
o
r
y
,
 
i
d
.
t
o
_
o
w
n
e
d
(
)
,
 
h
a
n
d
l
e
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
s
l
o
t
,
 
(
_
,
 
i
d
,
 
_
)
)
 
i
n
 
r
u
l
e
s
.
n
a
t
i
v
e
_
t
e
c
h
n
o
_
t
y
p
e
_
o
r
d
e
r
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
r
e
s
_
t
e
c
h
n
o
_
t
y
p
e
_
f
i
r
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
_
i
n
s
e
r
t
(
s
l
o
t
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
i
d
,
 
c
o
e
f
f
i
c
i
e
n
t
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
t
e
c
h
n
o
_
t
h
r
e
a
t
_
c
o
e
f
f
i
c
i
e
n
t
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, id) {
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
p
r
o
j
e
c
t
_
t
h
r
e
a
t
_
c
o
e
f
f
i
c
i
e
n
t
s
(
c
o
e
f
f
i
c
i
e
n
t
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
s
l
o
t
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
w
e
a
p
o
n
_
s
l
o
t
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
t
u
r
r
e
t
_
c
o
u
n
t
 
=
 
s
l
o
t
s
.
t
u
r
r
e
t
_
c
o
u
n
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
w
e
a
p
o
n
_
c
o
u
n
t
 
=
 
s
l
o
t
s
.
w
e
a
p
o
n
_
c
o
u
n
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
w
e
a
p
o
n
_
l
i
s
t
 
=
 
s
l
o
t
s
.
b
a
s
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
e
l
i
t
e
_
w
e
a
p
o
n
_
l
i
s
t
 
=
 
s
l
o
t
s
.
e
l
i
t
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
w
e
a
p
o
n
_
o
f
f
s
e
t
s
(
s
l
o
t
s
.
o
f
f
s
e
t
s
(
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
P
h
o
b
o
s
 
T
e
c
h
n
o
T
y
p
e
E
x
t
 
r
e
a
d
s
 
i
n
s
i
g
n
i
a
 
k
e
y
s
 
o
n
 
e
v
e
r
y
 
r
e
a
c
h
e
d
 
p
a
s
s
,
 
s
o
 
 
 
 
 
 
 
 
/
/
 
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
o
r
'
s
 
a
c
c
u
m
u
l
a
t
e
d
 
s
t
a
t
e
 
i
s
 
t
h
e
 
o
w
n
e
r
,
 
n
o
t
 
a
 
p
r
o
j
e
c
t
i
o
n
 
o
f
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
f
i
n
a
l
 
m
e
r
g
e
d
 
s
e
c
t
i
o
n
.
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
i
n
s
i
g
n
i
a
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
t
e
c
h
n
o
_
i
n
s
i
g
n
i
a
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
h
o
b
o
s
_
i
n
s
i
g
n
i
a
 
=
 
i
n
s
i
g
n
i
a
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
i
n
s
i
g
n
i
a
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
t
e
c
h
n
o
_
a
r
e
s
_
i
n
s
i
g
n
i
a
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
a
r
e
s
_
i
n
s
i
g
n
i
a
 
=
 
i
n
s
i
g
n
i
a
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
r
u
l
e
s
.
c
r
a
t
e
_
r
u
l
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
c
r
a
t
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
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
p
o
w
e
r
u
p
s
 
=
 
p
r
o
c
e
s
s
e
d
.
p
o
w
e
r
u
p
s
(
)
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
m
e
t
a
l
l
i
c
_
d
e
b
r
i
s
 
=
 
p
r
o
c
e
s
s
e
d
.
m
e
t
a
l
l
i
c
_
d
e
b
r
i
s
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
w
e
a
t
h
e
r
_
c
o
n
_
c
l
o
u
d
s
 
=
 
p
r
o
c
e
s
s
e
d
.
w
e
a
t
h
e
r
_
c
o
n
_
c
l
o
u
d
s
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
w
e
a
t
h
e
r
_
c
o
n
_
b
o
l
t
s
 
=
 
p
r
o
c
e
s
s
e
d
.
w
e
a
t
h
e
r
_
c
o
n
_
b
o
l
t
s
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
[
a
m
e
r
,
 
a
l
l
y
,
 
s
o
v
,
 
y
u
r
i
]
 
=
 
p
r
o
c
e
s
s
e
d
.
p
a
r
a
d
r
o
p
_
i
n
f
a
n
t
r
y
(
)
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
a
m
e
r
_
p
a
r
a
d
r
o
p
.
i
n
f
a
n
t
r
y
 
=
 
a
m
e
r
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
a
l
l
y
_
p
a
r
a
d
r
o
p
.
i
n
f
a
n
t
r
y
 
=
 
a
l
l
y
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
s
o
v
_
p
a
r
a
d
r
o
p
.
i
n
f
a
n
t
r
y
 
=
 
s
o
v
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
y
u
r
i
_
p
a
r
a
d
r
o
p
.
i
n
f
a
n
t
r
y
 
=
 
y
u
r
i
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
a
n
i
m
_
t
o
_
i
n
f
a
n
t
r
y
 
=
 
p
r
o
c
e
s
s
e
d
.
a
n
i
m
_
t
o
_
i
n
f
a
n
t
r
y
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
s
e
c
r
e
t
_
l
a
b
_
c
h
o
i
c
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
s
e
c
r
e
t
_
l
a
b
_
c
h
o
i
c
e
s
(
)
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
d
e
f
a
u
l
t
_
m
i
r
a
g
e
_
d
i
s
g
u
i
s
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
d
e
f
a
u
l
t
_
m
i
r
a
g
e
_
d
i
s
g
u
i
s
e
s
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
i
n
f
a
n
t
r
y
_
d
i
s
g
u
i
s
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
i
n
f
a
n
t
r
y
_
d
i
s
g
u
i
s
e
s
(
)
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
b
r
i
d
g
e
_
r
u
l
e
s
.
e
x
p
l
o
s
i
o
n
s
 
=
 
p
r
o
c
e
s
s
e
d
.
b
r
i
d
g
e
_
e
x
p
l
o
s
i
o
n
s
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
g
r
a
v
i
t
y
 
=
 
p
r
o
c
e
s
s
e
d
.
g
r
a
v
i
t
y
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
w
i
n
d
_
d
i
r
e
c
t
i
o
n
 
=
 
p
r
o
c
e
s
s
e
d
.
w
i
n
d
_
d
i
r
e
c
t
i
o
n
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
d
i
f
f
i
c
u
l
t
y
_
r
o
w
s
 
=
 
*
p
r
o
c
e
s
s
e
d
.
d
i
f
f
i
c
u
l
t
y
_
r
o
w
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
d
e
t
a
i
l
 
=
 
p
r
o
c
e
s
s
e
d
.
d
e
t
a
i
l
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
t
a
l
k
_
b
u
b
b
l
e
_
t
i
m
e
 
=
 
p
r
o
c
e
s
s
e
d
.
t
a
l
k
_
b
u
b
b
l
e
_
t
i
m
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
s
p
o
t
l
i
g
h
t
 
=
 
p
r
o
c
e
s
s
e
d
.
s
p
o
t
l
i
g
h
t
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
d
a
m
a
g
e
,
 
b
l
a
s
t
,
 
b
e
a
m
,
 
i
o
n
_
c
a
n
n
o
n
)
 
=
 
p
r
o
c
e
s
s
e
d
.
i
o
n
_
b
l
a
s
t
_
i
n
p
u
t
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
b
r
i
d
g
e
_
w
a
r
h
e
a
d
s
.
i
o
n
_
c
a
n
n
o
n
_
n
a
m
e
 
=
 
i
o
n
_
c
a
n
n
o
n
.
t
o
_
o
w
n
e
d
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
i
o
n
_
c
a
n
n
o
n
_
d
a
m
a
g
e
 
=
 
d
a
m
a
g
e
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
i
o
n
_
b
l
a
s
t
_
a
n
i
m
 
=
 
b
l
a
s
t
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
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
i
o
n
_
b
e
a
m
_
a
n
i
m
 
=
 
b
e
a
m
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
;
 
 
 
 
 
 
 
 
l
e
t
 
(
a
m
b
i
e
n
t
_
r
a
t
e
,
 
a
m
b
i
e
n
t
_
s
t
e
p
)
 
=
 
p
r
o
c
e
s
s
e
d
.
a
m
b
i
e
n
t
_
c
h
a
n
g
e
_
i
n
p
u
t
s
(
)
;
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
a
m
b
i
e
n
t
_
c
h
a
n
g
e
_
r
a
t
e
_
n
o
n
z
e
r
o
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
a
m
b
i
e
n
t
_
c
h
a
n
g
e
_
i
n
t
e
r
v
a
l
_
f
r
a
m
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
a
m
b
i
e
n
t
_
c
h
a
n
g
e
_
s
t
e
p
,
 
 
 
 
 
 
 
 
)
 
=
 
a
m
b
i
e
n
t
_
c
h
a
n
g
e
_
t
e
r
m
s
(
 
 
 
 
 
 
 
 
 
 
 
 
f
6
4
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
a
m
b
i
e
n
t
_
r
a
t
e
.
b
i
t
s
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
6
4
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
a
m
b
i
e
n
t
_
s
t
e
p
.
b
i
t
s
(
)
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
p
r
i
s
m
_
s
u
p
p
o
r
t
 
=
 
p
r
o
c
e
s
s
e
d
.
p
r
i
s
m
_
s
u
p
p
o
r
t
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
p
a
t
r
o
l
_
s
c
a
n
_
m
i
n
u
t
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
p
a
t
r
o
l
_
s
c
a
n
_
m
i
n
u
t
e
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
a
i
_
h
a
t
e
_
d
e
l
a
y
s
 
=
 
p
r
o
c
e
s
s
e
d
.
a
i
_
h
a
t
e
_
d
e
l
a
y
s
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
(
r
u
l
e
s
.
g
e
n
e
r
a
l
.
s
h
r
o
u
d
_
g
r
o
w
,
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
s
h
r
o
u
d
_
r
a
t
e
)
 
=
 
p
r
o
c
e
s
s
e
d
.
s
h
r
o
u
d
_
g
r
o
w
t
h
_
i
n
p
u
t
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
f
o
g
_
r
a
t
e
 
=
 
p
r
o
c
e
s
s
e
d
.
f
o
g
_
r
a
t
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
p
r
i
s
m
_
t
y
p
e
 
=
 
p
r
o
c
e
s
s
e
d
.
p
r
i
s
m
_
t
y
p
e
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
t
i
m
e
r
_
b
l
i
n
k
_
c
o
l
o
r
_
s
c
h
e
m
e
 
=
 
p
r
o
c
e
s
s
e
d
.
t
i
m
e
r
_
b
l
i
n
k
_
c
o
l
o
r
_
s
c
h
e
m
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
m
i
s
s
i
n
g
_
c
a
m
e
o
 
=
 
p
r
o
c
e
s
s
e
d
.
m
i
s
s
i
n
g
_
c
a
m
e
o
(
)
.
t
o
_
o
w
n
e
d
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
(
d
r
o
p
_
z
o
n
e
_
a
n
i
m
,
 
d
r
o
p
_
z
o
n
e
_
r
a
d
i
u
s
)
 
=
 
p
r
o
c
e
s
s
e
d
.
d
r
o
p
_
z
o
n
e
_
c
o
n
t
r
o
l
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
d
r
o
p
_
z
o
n
e
_
a
n
i
m
 
=
 
d
r
o
p
_
z
o
n
e
_
a
n
i
m
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
d
r
o
p
_
z
o
n
e
_
r
a
d
i
u
s
 
=
 
d
r
o
p
_
z
o
n
e
_
r
a
d
i
u
s
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
b
e
h
i
n
d
 
=
 
p
r
o
c
e
s
s
e
d
.
b
e
h
i
n
d
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
p
r
e
r
e
q
u
i
s
i
t
e
_
p
r
o
c
_
a
l
t
e
r
n
a
t
e
 
=
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
p
r
e
r
e
q
u
i
s
i
t
e
_
p
r
o
c
_
a
l
t
e
r
n
a
t
e
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
p
r
e
r
e
q
u
i
s
i
t
e
_
l
i
s
t
s
 
=
 
p
r
o
c
e
s
s
e
d
.
p
r
e
r
e
q
u
i
s
i
t
e
_
l
i
s
t
s
(
)
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
s
(
)
.
c
l
o
n
e
d
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
_
a
l
t
e
r
n
a
t
e
s
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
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
l
a
t
_
m
a
p
(
|
c
a
t
a
l
o
g
|
 
c
a
t
a
l
o
g
.
g
r
o
u
p
s
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
f
l
a
t
_
m
a
p
(
|
g
r
o
u
p
|
 
g
r
o
u
p
.
a
l
t
e
r
n
a
t
e
s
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
_
m
a
p
(
|
a
l
t
e
r
n
a
t
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
a
l
t
e
r
n
a
t
e
.
c
a
t
e
g
o
r
y
(
)
,
 
a
l
t
e
r
n
a
t
e
.
i
d
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
b
u
i
l
d
i
n
g
_
t
y
p
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
b
u
i
l
d
i
n
g
_
t
y
p
e
s
(
)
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
l
i
g
h
t
n
i
n
g
,
 
w
e
a
t
h
e
r
_
a
n
i
m
,
 
n
u
l
l
i
f
y
_
a
n
i
m
,
 
s
p
l
a
s
h
)
 
=
 
p
r
o
c
e
s
s
e
d
.
s
e
l
e
c
t
_
a
n
i
m
_
r
u
l
e
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
l
i
g
h
t
n
i
n
g
_
w
a
r
h
e
a
d
 
=
 
l
i
g
h
t
n
i
n
g
.
t
o
_
o
w
n
e
d
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
w
e
a
t
h
e
r
_
c
o
n
_
b
o
l
t
_
e
x
p
l
o
s
i
o
n
 
=
 
w
e
a
t
h
e
r
_
a
n
i
m
.
t
o
_
o
w
n
e
d
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
w
e
a
p
o
n
_
n
u
l
l
i
f
y
_
a
n
i
m
 
=
 
n
u
l
l
i
f
y
_
a
n
i
m
.
t
o
_
o
w
n
e
d
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
c
o
m
b
a
t
_
d
a
m
a
g
e
.
s
p
l
a
s
h
_
l
i
s
t
 
=
 
s
p
l
a
s
h
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
c
o
m
b
a
t
_
d
a
m
a
g
e
.
a
m
m
o
_
c
r
a
t
e
_
d
a
m
a
g
e
 
=
 
p
r
o
c
e
s
s
e
d
.
a
m
m
o
_
c
r
a
t
e
_
d
a
m
a
g
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
c
o
m
b
a
t
_
d
a
m
a
g
e
.
t
i
b
e
r
i
u
m
_
e
x
p
l
o
s
i
o
n
_
d
a
m
a
g
e
 
=
 
p
r
o
c
e
s
s
e
d
.
t
i
b
e
r
i
u
m
_
e
x
p
l
o
s
i
o
n
_
d
a
m
a
g
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
c
o
m
b
a
t
_
d
a
m
a
g
e
.
d
e
a
t
h
_
w
e
a
p
o
n
 
=
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
c
o
m
b
a
t
_
d
a
m
a
g
e
_
d
e
a
t
h
_
w
e
a
p
o
n
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
c
o
n
v
e
n
t
i
o
n
a
l
,
 
e
m
_
e
f
f
e
c
t
,
 
s
p
a
r
k
y
,
 
a
n
i
m
_
l
i
s
t
,
 
d
e
b
r
i
s
_
t
y
p
e
s
,
 
v
e
r
s
e
s
,
 
a
r
e
s
_
v
e
r
s
e
s
)
 
i
n
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
w
a
r
h
e
a
d
_
r
e
a
d
_
s
t
a
t
e
s
(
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
w
a
r
h
e
a
d
)
 
=
 
r
u
l
e
s
.
w
a
r
h
e
a
d
_
m
u
t
(
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
c
o
n
v
e
n
t
i
o
n
a
l
 
=
 
c
o
n
v
e
n
t
i
o
n
a
l
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
e
m
_
e
f
f
e
c
t
 
=
 
e
m
_
e
f
f
e
c
t
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
s
p
a
r
k
y
 
=
 
s
p
a
r
k
y
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
a
n
i
m
_
l
i
s
t
 
=
 
a
n
i
m
_
l
i
s
t
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
d
e
b
r
i
s
_
t
y
p
e
s
 
=
 
d
e
b
r
i
s
_
t
y
p
e
s
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
v
e
r
s
e
s
_
f
6
4
 
=
 
v
e
r
s
e
s
.
m
a
p
(
|
v
a
l
u
e
|
 
f
6
4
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
b
i
t
s
(
)
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
i
n
s
t
a
l
l
_
a
r
e
s
_
v
e
r
s
e
s
(
a
r
e
s
_
v
e
r
s
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
w
a
r
h
e
a
d
_
p
a
r
t
i
c
l
e
_
s
t
a
t
e
s
(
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
w
a
r
h
e
a
d
)
 
=
 
r
u
l
e
s
.
w
a
r
h
e
a
d
_
m
u
t
(
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
 
=
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
 
 
 
 
 
 
 
 
 
 
 
 
c
a
t
e
g
o
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
n
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
e
m
p
,
 
 
 
 
 
 
 
 
 
 
 
 
a
b
i
l
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
m
e
n
t
,
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
a
l
l
o
w
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
t
u
r
r
e
t
_
r
o
t
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
r
c
r
a
f
t
_
c
r
a
s
h
a
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
t
a
i
n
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
,
 
 
 
 
 
 
 
 
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
t
e
c
h
n
o
_
s
t
a
t
e
s
(
)
 
 
 
 
 
 
 
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
a
r
e
s
_
t
e
c
h
n
o
_
r
u
l
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
m
p
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
b
i
l
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
m
e
n
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
a
l
l
o
w
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
u
r
r
e
t
_
r
o
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
i
r
c
r
a
f
t
_
c
r
a
s
h
a
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
t
a
i
n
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
r
e
t
a
i
n
e
d
 
c
a
n
o
p
y
 
k
e
y
 
c
a
n
 
e
n
a
b
l
e
 
A
r
e
s
 
i
n
 
a
 
s
t
o
c
k
-
w
a
y
 
g
a
m
e
 
t
o
o
.
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
r
e
t
a
i
n
e
d
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
t
e
c
h
n
o
_
c
o
m
b
a
t
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
t
e
c
h
n
o
_
c
o
m
b
a
t
_
r
u
l
e
s
(
r
e
t
a
i
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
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
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
e
n
a
b
l
e
d
,
 
o
p
t
i
o
n
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
s
p
o
t
l
i
g
h
t
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
a
r
e
s
_
s
p
o
t
l
i
g
h
t
(
e
n
a
b
l
e
d
,
 
o
p
t
i
o
n
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
r
e
t
a
i
n
e
d
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
s
u
p
e
r
_
w
e
a
p
o
n
_
t
e
c
h
n
o
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
s
u
p
e
r
_
w
e
a
p
o
n
_
t
e
c
h
n
o
_
r
u
l
e
s
(
r
e
t
a
i
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
g
r
o
u
p
)
 
i
n
 
p
r
o
c
e
s
s
e
d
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
_
g
r
o
u
p
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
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
_
g
r
o
u
p
(
g
r
o
u
p
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
d
r
i
v
e
r
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
d
r
i
v
e
r
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
d
r
i
v
e
r
_
r
u
l
e
s
(
d
r
i
v
e
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
b
o
u
n
t
y
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
b
o
u
n
t
y
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
b
o
u
n
t
y
_
r
u
l
e
s
(
b
o
u
n
t
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
c
r
e
w
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
c
r
e
w
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
c
r
e
w
_
r
u
l
e
s
(
c
r
e
w
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
i
n
f
i
l
t
r
a
t
i
o
n
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
i
n
f
i
l
t
r
a
t
i
o
n
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
,
 
n
a
m
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
i
n
f
i
l
t
r
a
t
i
o
n
_
r
u
l
e
s
(
i
n
f
i
l
t
r
a
t
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
v
e
t
e
r
a
n
c
y
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
v
e
t
e
r
a
n
c
y
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
a
r
e
s
_
v
e
t
e
r
a
n
c
y
(
v
e
t
e
r
a
n
c
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
p
r
o
d
u
c
t
i
o
n
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
p
r
o
d
u
c
t
i
o
n
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
a
r
e
s
_
p
r
o
d
u
c
t
i
o
n
(
p
r
o
d
u
c
t
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
c
u
r
s
o
r
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
c
u
r
s
o
r
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
a
r
e
s
_
c
u
r
s
o
r
s
(
c
u
r
s
o
r
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
r
e
s
 
V
a
l
i
d
a
t
e
T
h
i
n
g
s
1
0
0
6
7
7
B
0
 
(
h
o
o
k
6
8
7
C
1
6
)
,
 
a
f
t
e
r
 
e
v
e
r
y
 
I
N
I
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
a
d
:
 
a
 
F
a
c
t
o
r
y
=
 
b
u
i
l
d
i
n
g
 
c
a
n
n
o
t
 
b
e
 
a
 
C
l
o
n
e
d
A
t
 
s
o
u
r
c
e
 
n
o
r
 
a
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
C
l
o
n
i
n
g
F
a
c
i
l
i
t
y
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
a
c
t
o
r
i
e
s
:
 
H
a
s
h
S
e
t
<
S
t
r
i
n
g
>
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
o
b
j
e
c
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
=
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
&
&
 
o
b
j
e
c
t
.
f
a
c
t
o
r
y
_
t
y
p
e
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
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
o
b
j
e
c
t
|
 
o
b
j
e
c
t
.
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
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
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
o
b
j
e
c
t
 
i
n
 
&
m
u
t
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
a
c
t
o
r
y
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
=
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
&
&
 
o
b
j
e
c
t
.
f
a
c
t
o
r
y
_
t
y
p
e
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
a
r
e
s
_
p
r
o
d
u
c
t
i
o
n
_
m
u
t
(
)
.
v
a
l
i
d
a
t
e
(
f
a
c
t
o
r
y
,
 
|
s
o
u
r
c
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
c
t
o
r
i
e
s
.
c
o
n
t
a
i
n
s
(
&
s
o
u
r
c
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
a
c
a
d
e
m
y
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
a
c
a
d
e
m
y
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
,
 
n
a
m
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
a
c
a
d
e
m
y
(
a
c
a
d
e
m
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
r
e
t
a
i
n
e
d
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
c
l
o
a
k
_
p
o
w
e
r
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
c
l
o
a
k
_
p
o
w
e
r
_
r
u
l
e
s
(
r
e
t
a
i
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
r
e
s
 
V
a
l
i
d
a
t
e
T
h
i
n
g
s
1
0
0
6
7
7
B
0
 
(
h
o
o
k
6
8
7
C
1
6
)
,
 
a
f
t
e
r
 
e
v
e
r
y
 
I
N
I
 
r
e
a
d
:
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
P
o
w
e
r
e
d
B
y
 
r
e
p
l
a
c
e
s
 
P
o
w
e
r
e
d
U
n
i
t
,
 
a
n
d
 
a
 
P
o
w
e
r
s
U
n
i
t
 
n
a
m
i
n
g
 
a
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
P
o
w
e
r
e
d
B
y
 
t
y
p
e
 
i
s
 
c
l
e
a
r
e
d
.
 
B
o
t
h
 
w
r
i
t
e
 
t
h
e
 
l
i
v
e
 
T
y
p
e
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
p
o
w
e
r
e
d
_
b
y
_
t
y
p
e
s
:
 
H
a
s
h
S
e
t
<
S
t
r
i
n
g
>
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
o
b
j
e
c
t
|
 
!
o
b
j
e
c
t
.
c
l
o
a
k
_
p
o
w
e
r
(
)
.
p
o
w
e
r
e
d
_
b
y
(
)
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
o
b
j
e
c
t
|
 
o
b
j
e
c
t
.
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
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
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
o
b
j
e
c
t
 
i
n
 
&
m
u
t
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
!
o
b
j
e
c
t
.
c
l
o
a
k
_
p
o
w
e
r
(
)
.
p
o
w
e
r
e
d
_
b
y
(
)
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
o
w
e
r
e
d
_
u
n
i
t
 
=
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
b
j
e
c
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
o
w
e
r
s
_
u
n
i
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
u
n
i
t
|
 
p
o
w
e
r
e
d
_
b
y
_
t
y
p
e
s
.
c
o
n
t
a
i
n
s
(
&
u
n
i
t
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
o
w
e
r
s
_
u
n
i
t
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
a
r
e
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
w
a
r
h
e
a
d
_
s
t
a
t
e
s
(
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
w
a
r
h
e
a
d
)
 
=
 
r
u
l
e
s
.
w
a
r
h
e
a
d
_
m
u
t
(
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
b
i
n
d
_
a
r
e
s
_
r
u
l
e
s
(
a
r
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
a
r
m
o
r
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
o
b
j
e
c
t
_
a
r
m
o
r
_
s
t
a
t
e
s
(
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
c
a
t
e
g
o
r
y
)
 
=
 
c
a
t
e
g
o
r
y
 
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
i
n
d
_
a
r
m
o
r
(
a
r
m
o
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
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
t
e
r
r
a
i
n
)
 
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
o
b
j
e
c
t
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
_
m
u
t
(
&
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
.
b
i
n
d
_
a
r
m
o
r
(
a
r
m
o
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
m
i
s
s
i
l
e
_
r
o
t
_
v
a
r
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
s
a
f
e
t
y
_
a
l
t
i
t
u
d
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
l
i
n
e
_
t
r
a
i
l
_
c
o
l
o
r
_
o
v
e
r
r
i
d
e
,
 
 
 
 
 
 
 
 
)
 
=
 
p
r
o
c
e
s
s
e
d
.
p
r
o
j
e
c
t
i
l
e
_
r
u
l
e
_
c
o
n
t
r
o
l
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
c
h
r
o
n
o
_
b
e
a
m
_
c
o
l
o
r
 
=
 
p
r
o
c
e
s
s
e
d
.
c
h
r
o
n
o
_
b
e
a
m
_
c
o
l
o
r
(
)
;
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
p
a
r
a
c
h
u
t
e
_
m
a
x
_
f
a
l
l
_
r
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
n
o
_
p
a
r
a
c
h
u
t
e
_
m
a
x
_
f
a
l
l
_
r
a
t
e
,
 
 
 
 
 
 
 
 
)
 
=
 
p
r
o
c
e
s
s
e
d
.
f
a
l
l
_
r
a
t
e
_
c
o
n
t
r
o
l
s
(
)
;
 
 
 
 
 
 
 
 
[
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
a
l
l
i
e
d
_
s
u
r
v
i
v
o
r
_
d
i
v
i
s
o
r
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
s
o
v
i
e
t
_
s
u
r
v
i
v
o
r
_
d
i
v
i
s
o
r
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
t
h
i
r
d
_
s
u
r
v
i
v
o
r
_
d
i
v
i
s
o
r
,
 
 
 
 
 
 
 
 
]
 
=
 
p
r
o
c
e
s
s
e
d
.
s
u
r
v
i
v
o
r
_
d
i
v
i
s
o
r
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
m
a
x
i
m
u
m
_
c
h
e
e
r
_
r
a
t
e
 
=
 
p
r
o
c
e
s
s
e
d
.
m
a
x
i
m
u
m
_
c
h
e
e
r
_
r
a
t
e
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
c
o
m
p
_
e
a
s
y
_
b
o
n
u
s
 
=
 
p
r
o
c
e
s
s
e
d
.
c
o
m
p
_
e
a
s
y
_
b
o
n
u
s
(
)
;
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
i
n
f
a
n
t
r
y
_
r
e
p
a
i
r
_
s
t
e
p
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
u
n
i
t
_
r
e
p
a
i
r
_
r
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
i
n
f
a
n
t
r
y
_
r
e
p
a
i
r
_
r
a
t
e
,
 
 
 
 
 
 
 
 
)
 
=
 
p
r
o
c
e
s
s
e
d
.
r
e
p
a
i
r
_
s
e
r
v
i
c
e
_
i
n
p
u
t
s
(
)
;
 
 
 
 
 
 
 
 
[
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
e
x
t
r
a
_
u
n
i
t
_
l
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
e
x
t
r
a
_
i
n
f
a
n
t
r
y
_
l
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
e
x
t
r
a
_
a
i
r
c
r
a
f
t
_
l
i
g
h
t
,
 
 
 
 
 
 
 
 
]
 
=
 
p
r
o
c
e
s
s
e
d
.
c
l
a
s
s
_
e
x
t
r
a
_
l
i
g
h
t
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
c
h
a
r
g
e
_
t
o
_
d
r
a
i
n
_
r
a
t
i
o
 
=
 
p
r
o
c
e
s
s
e
d
.
c
h
a
r
g
e
_
t
o
_
d
r
a
i
n
_
r
a
t
i
o
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
e
a
p
o
n
_
n
a
m
e
_
c
o
u
n
t
s
 
=
 
H
a
s
h
M
a
p
:
:
<
S
t
r
i
n
g
,
 
u
s
i
z
e
>
:
:
n
e
w
(
)
;
 
 
 
 
 
 
 
 
f
o
r
 
w
e
a
p
o
n
 
i
n
 
p
r
o
c
e
s
s
e
d
.
w
e
a
p
o
n
_
s
t
a
t
e
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
*
w
e
a
p
o
n
_
n
a
m
e
_
c
o
u
n
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
w
e
a
p
o
n
.
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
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
 
+
=
 
1
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
a
r
h
e
a
d
_
n
a
m
e
_
c
o
u
n
t
s
 
=
 
H
a
s
h
M
a
p
:
:
<
S
t
r
i
n
g
,
 
u
s
i
z
e
>
:
:
n
e
w
(
)
;
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
.
.
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
w
a
r
h
e
a
d
_
r
e
a
d
_
s
t
a
t
e
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
*
w
a
r
h
e
a
d
_
n
a
m
e
_
c
o
u
n
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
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
 
+
=
 
1
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
w
e
a
p
o
n
 
i
n
 
p
r
o
c
e
s
s
e
d
.
w
e
a
p
o
n
_
s
t
a
t
e
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
b
s
t
r
a
c
t
4
1
0
8
0
0
 
t
r
u
n
c
a
t
e
s
 
s
t
o
r
e
d
 
I
D
s
 
t
o
2
4
 
b
y
t
e
s
,
 
b
u
t
 
n
a
t
i
v
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
i
n
d
O
r
A
l
l
o
c
a
t
e
 
c
o
m
p
a
r
e
s
 
t
h
e
 
f
u
l
l
 
i
n
c
o
m
i
n
g
 
n
a
m
e
.
 
D
o
 
n
o
t
 
a
l
i
a
s
 
t
w
o
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
s
u
c
h
 
T
y
p
e
s
 
t
h
r
o
u
g
h
 
A
c
t
i
o
n
4
2
'
s
 
o
r
d
i
n
a
l
 
l
o
o
k
u
p
.
 
T
h
e
 
w
i
d
e
r
 
e
x
i
s
t
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
n
a
m
e
-
p
r
o
j
e
c
t
i
o
n
 
l
i
m
i
t
a
t
i
o
n
 
r
e
m
a
i
n
s
 
i
s
s
u
e
1
7
8
4
,
 
w
i
t
h
o
u
t
 
r
e
j
e
c
t
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
u
n
r
e
l
a
t
e
d
 
c
u
s
t
o
m
 
s
c
e
n
a
r
i
o
s
 
a
t
 
l
o
a
d
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
u
n
a
m
b
i
g
u
o
u
s
 
=
 
w
e
a
p
o
n
_
n
a
m
e
_
c
o
u
n
t
s
[
&
w
e
a
p
o
n
.
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
]
 
=
=
 
1
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
w
e
a
p
o
n
.
w
a
r
h
e
a
d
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
n
a
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
_
n
a
m
e
_
c
o
u
n
t
s
.
g
e
t
(
&
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
=
=
 
S
o
m
e
(
&
1
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
w
e
a
p
o
n
_
a
r
r
a
y
.
p
u
s
h
(
(
w
e
a
p
o
n
.
i
d
.
t
o
_
o
w
n
e
d
(
)
,
 
u
n
a
m
b
i
g
u
o
u
s
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
s
p
e
e
d
_
t
y
p
e
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
u
n
i
t
_
s
p
e
e
d
_
t
y
p
e
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Vehicle, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
s
p
e
e
d
_
t
y
p
e
 
=
 
s
p
e
e
d
_
t
y
p
e
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
a
i
r
s
t
r
i
k
e
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
a
i
r
s
t
r
i
k
e
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
a
i
r
s
t
r
i
k
e
 
=
 
a
i
r
s
t
r
i
k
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
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
r
e
c
o
i
l
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
r
e
c
o
i
l
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
r
e
c
o
i
l
 
=
 
r
e
c
o
i
l
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
s
e
g
m
e
n
t
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
r
a
d
i
a
l
_
f
i
r
e
_
s
e
g
m
e
n
t
s
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
r
a
d
i
a
l
_
f
i
r
e
_
s
e
g
m
e
n
t
s
 
=
 
s
e
g
m
e
n
t
s
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
o
f
f
s
e
t
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
l
e
p
t
o
n
_
m
i
n
d
_
c
o
n
t
r
o
l
_
o
f
f
s
e
t
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
l
e
p
t
o
n
_
m
i
n
d
_
c
o
n
t
r
o
l
_
o
f
f
s
e
t
 
=
 
o
f
f
s
e
t
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
p
r
e
r
e
q
u
i
s
i
t
e
,
 
p
r
e
r
e
q
u
i
s
i
t
e
_
o
v
e
r
r
i
d
e
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
p
r
e
r
e
q
u
i
s
i
t
e
_
s
t
a
t
e
s
(
)
 
 
 
 
 
 
 
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
e
r
e
q
u
i
s
i
t
e
 
=
 
p
r
e
r
e
q
u
i
s
i
t
e
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
e
r
e
q
u
i
s
i
t
e
_
o
v
e
r
r
i
d
e
 
=
 
p
r
e
r
e
q
u
i
s
i
t
e
_
o
v
e
r
r
i
d
e
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
g
u
n
n
e
r
_
t
u
r
r
e
t
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
g
u
n
n
e
r
_
t
u
r
r
e
t
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
g
u
n
n
e
r
 
=
 
g
u
n
n
e
r
_
t
u
r
r
e
t
s
.
i
s
_
g
u
n
n
e
r
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
g
u
n
n
e
r
_
t
u
r
r
e
t
s
 
=
 
g
u
n
n
e
r
_
t
u
r
r
e
t
s
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
i
s
_
g
a
t
t
l
i
n
g
,
 
s
t
a
g
e
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
g
a
t
t
l
i
n
g
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
i
s
_
g
a
t
t
l
i
n
g
 
=
 
i
s
_
g
a
t
t
l
i
n
g
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
g
a
t
t
l
i
n
g
_
s
t
a
g
e
s
 
=
 
*
s
t
a
g
e
s
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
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
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
s
t
a
t
e
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
f
a
c
t
o
r
y
_
o
w
n
e
r
_
s
t
a
t
e
s
(
)
 
{
                if let Some(handle) = rules.object_handle_by_id(category, name) {
                    let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
f
a
c
t
o
r
y
_
o
w
n
e
r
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
o
r
 
(
n
a
m
e
,
 
s
t
a
t
e
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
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
a
c
t
o
r
y
_
s
t
a
t
e
s
(
)
 
{
                if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                    let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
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
a
c
t
o
r
y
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
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
r
e
f
e
r
e
n
c
e
s
,
 
i
m
a
g
e
,
 
c
r
u
s
h
_
s
o
u
n
d
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
t
e
c
h
n
o
_
r
e
f
e
r
e
n
c
e
_
s
t
a
t
e
s
(
)
 
 
 
 
 
 
 
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
i
m
a
g
e
_
s
t
a
t
e
(
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
c
r
u
s
h
_
s
o
u
n
d
 
=
 
c
r
u
s
h
_
s
o
u
n
d
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
f
e
r
e
n
c
e
s
.
a
p
p
l
y
_
t
o
(
o
b
j
e
c
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
t
r
a
i
l
e
r
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
a
i
r
c
r
a
f
t
_
t
r
a
i
l
e
r
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Aircraft, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
a
i
r
c
r
a
f
t
_
t
r
a
i
l
e
r
(
t
r
a
i
l
e
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
c
a
t
e
g
o
r
y
,
 
n
a
m
e
,
 
s
h
a
d
o
w
_
i
n
d
e
x
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
v
o
x
e
l
_
s
h
a
d
o
w
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(category, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
s
e
t
_
v
o
x
e
l
_
s
h
a
d
o
w
_
i
n
d
e
x
(
s
h
a
d
o
w
_
i
n
d
e
x
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
p
i
p
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
i
n
f
a
n
t
r
y
_
p
i
p
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Infantry, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
i
n
f
a
n
t
r
y
_
p
i
p
s
(
p
i
p
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
c
i
v
i
l
i
a
n
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
i
n
f
a
n
t
r
y
_
c
i
v
i
l
i
a
n
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Infantry, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
c
i
v
i
l
i
a
n
 
=
 
c
i
v
i
l
i
a
n
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
s
p
a
r
k
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
i
n
f
a
n
t
r
y
_
d
a
m
a
g
e
_
s
p
a
r
k
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Infantry, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
d
a
m
a
g
e
_
s
p
a
r
k
s
 
=
 
s
p
a
r
k
s
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
a
r
t
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
i
n
f
a
n
t
r
y
_
a
r
t
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Infantry, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
i
n
f
a
n
t
r
y
_
a
r
t
(
a
r
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
b
a
n
k
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
i
n
f
a
n
t
r
y
_
s
e
q
u
e
n
c
e
_
b
a
n
k
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Infantry, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
i
n
f
a
n
t
r
y
_
s
e
q
u
e
n
c
e
_
b
a
n
k
(
b
a
n
k
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
f
l
a
g
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
i
n
f
a
n
t
r
y
_
i
n
f
i
l
t
r
a
t
i
o
n
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Infantry, name) {
                let object = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
i
n
f
a
n
t
r
y
_
i
n
f
i
l
t
r
a
t
i
o
n
(
f
l
a
g
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
n
i
m
_
t
y
p
e
_
a
r
t
_
r
e
a
d
_
s
t
a
t
e
s
 
=
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
i
m
_
t
y
p
e
_
a
r
t
_
r
e
a
d
_
s
t
a
t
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
(
n
a
m
e
,
 
r
e
a
d
)
|
 
(
n
a
m
e
.
t
o
_
o
w
n
e
d
(
)
,
 
r
e
a
d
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
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
n
i
m
_
t
y
p
e
_
n
a
m
e
s
.
e
x
t
e
n
d
(
 
 
 
 
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
p
r
o
c
e
s
s
i
n
g
:
:
a
n
i
m
_
t
y
p
e
_
r
u
n
t
i
m
e
_
k
e
y
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
i
m
_
t
y
p
e
_
a
r
t
_
r
e
a
d
_
s
t
a
t
e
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
(
n
a
m
e
,
 
_
)
|
 
n
a
m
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
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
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
 
k
e
y
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
n
i
m
_
t
y
p
e
_
i
m
a
g
e
s
 
=
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
i
m
_
t
y
p
e
_
i
m
a
g
e
_
s
t
a
t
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
(
n
a
m
e
,
 
i
m
a
g
e
)
|
 
(
n
a
m
e
.
t
o
_
o
w
n
e
d
(
)
,
 
i
m
a
g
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
 
 
 
 
 
 
 
 
r
u
l
e
s
.
a
n
i
m
_
t
y
p
e
_
r
e
f
e
r
e
n
c
e
s
 
=
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
i
m
_
t
y
p
e
_
r
e
f
e
r
e
n
c
e
_
s
t
a
t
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
(
n
a
m
e
,
 
r
e
f
e
r
e
n
c
e
s
)
|
 
(
n
a
m
e
.
t
o
_
o
w
n
e
d
(
)
,
 
r
e
f
e
r
e
n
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
 
 
 
 
 
 
 
 
r
u
l
e
s
.
u
n
i
t
_
s
h
p
_
r
e
a
d
_
s
t
a
t
e
s
 
=
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
i
t
_
s
h
p
_
r
e
a
d
_
s
t
a
t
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
(
n
a
m
e
,
 
s
t
a
t
e
)
|
 
(
n
a
m
e
.
t
o
_
o
w
n
e
d
(
)
,
 
*
s
t
a
t
e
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
 
 
 
 
 
 
 
 
/
/
 
B
u
i
l
d
i
n
g
 
c
t
o
r
4
5
D
F
1
3
 
/
 
R
e
a
d
I
N
I
4
6
1
2
2
5
.
.
4
6
1
2
5
D
:
 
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
-
r
e
s
i
d
e
n
t
 
 
 
 
 
 
 
 
/
/
 
o
w
n
e
r
 
r
e
t
a
i
n
e
d
 
+
E
F
0
 
a
c
r
o
s
s
 
r
e
a
c
h
e
d
 
r
u
l
e
s
 
p
a
s
s
e
s
 
a
n
d
 
e
x
a
c
t
 
A
R
T
 
r
e
a
d
s
.
 
 
 
 
 
 
 
 
/
/
 
P
r
o
j
e
c
t
i
o
n
 
r
e
c
e
i
v
e
s
 
i
t
s
 
r
e
s
u
l
t
;
 
R
U
L
E
S
 
F
o
u
n
d
a
t
i
o
n
 
i
s
 
n
o
t
 
a
n
 
i
n
p
u
t
.
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
c
o
n
f
i
g
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
s
e
c
r
e
t
_
l
a
b
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
s
e
t
_
s
e
c
r
e
t
_
l
a
b
(
c
o
n
f
i
g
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
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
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
_
i
d
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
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
_
g
e
o
m
e
t
r
i
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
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
 
=
 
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
_
i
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
b
a
s
e
_
r
e
s
e
r
v
a
t
i
o
n
_
s
p
a
c
i
n
g
 
=
 
b
u
i
l
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
b
a
s
e
_
r
e
s
e
r
v
a
t
i
o
n
_
w
r
i
t
e
r
_
e
l
i
g
i
b
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
h
e
n
_
s
o
m
e
(
r
u
l
e
s
.
a
i
_
b
a
s
e
_
s
p
a
c
i
n
g
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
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
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
e
x
t
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
b
u
i
l
d
i
n
g
_
t
y
p
e
_
e
x
t
_
s
t
a
t
e
s
(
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
h
a
n
d
l
e
)
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
,
 
n
a
m
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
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
 
=
 
&
m
u
t
 
r
u
l
e
s
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
b
i
n
d
_
b
u
i
l
d
i
n
g
_
t
y
p
e
_
e
x
t
(
e
x
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
I
B
a
s
e
N
o
r
m
a
l
 
j
o
i
n
s
 
t
h
e
 
b
a
s
e
-
r
e
s
e
r
v
a
t
i
o
n
 
g
a
t
e
 
a
b
o
v
e
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
b
a
s
e
_
r
e
s
e
r
v
a
t
i
o
n
_
s
p
a
c
i
n
g
 
=
 
b
u
i
l
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
b
a
s
e
_
r
e
s
e
r
v
a
t
i
o
n
_
w
r
i
t
e
r
_
e
l
i
g
i
b
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
h
e
n
_
s
o
m
e
(
r
u
l
e
s
.
a
i
_
b
a
s
e
_
s
p
a
c
i
n
g
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
r
e
s
 
C
o
m
p
l
e
t
e
I
n
i
t
i
a
l
i
z
a
t
i
o
n
 
1
0
0
0
D
3
8
0
 
(
h
o
o
k
 
0
x
6
7
9
C
A
F
)
,
 
o
n
c
e
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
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
s
 
a
b
o
v
e
 
a
r
e
 
f
i
n
a
l
:
 
a
 
r
u
b
b
l
e
 
p
a
i
r
 
s
h
a
r
e
s
 
o
n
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
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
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
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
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
:
F
o
u
n
d
a
t
i
o
n
>
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
o
b
j
e
c
t
|
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
=
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
o
b
j
e
c
t
|
 
(
o
b
j
e
c
t
.
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
,
 
o
b
j
e
c
t
.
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
.
c
l
o
n
e
(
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
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
o
b
j
e
c
t
 
i
n
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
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
o
b
j
e
c
t
|
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
=
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
m
p
l
e
t
e
_
b
u
i
l
d
i
n
g
_
t
y
p
e
_
e
x
t
(
|
n
a
m
e
|
 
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
s
.
g
e
t
(
&
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
f
l
a
g
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
b
u
i
l
d
i
n
g
_
s
p
o
t
l
i
g
h
t
_
f
l
a
g
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
h
a
s
_
s
p
o
t
l
i
g
h
t
 
=
 
f
l
a
g
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
l
i
g
h
t
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
b
u
i
l
d
i
n
g
_
l
i
g
h
t
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
p
r
o
j
e
c
t
_
b
u
i
l
d
i
n
g
_
l
i
g
h
t
(
l
i
g
h
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
u
p
g
r
a
d
e
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
b
u
i
l
d
i
n
g
_
u
p
g
r
a
d
e
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
p
r
o
j
e
c
t
_
b
u
i
l
d
i
n
g
_
u
p
g
r
a
d
e
(
u
p
g
r
a
d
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
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
e
x
t
r
a
_
p
o
w
e
r
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
b
u
i
l
d
i
n
g
_
e
x
t
r
a
_
p
o
w
e
r
_
s
t
a
t
e
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
e
x
t
r
a
_
p
o
w
e
r
 
=
 
e
x
t
r
a
_
p
o
w
e
r
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
o
f
f
s
e
t
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
b
u
i
l
d
i
n
g
_
t
a
r
g
e
t
_
c
o
o
r
d
_
o
f
f
s
e
t
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
s
e
t
_
t
a
r
g
e
t
_
c
o
o
r
d
_
o
f
f
s
e
t
(
o
f
f
s
e
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
l
o
c
a
t
i
o
n
1
,
 
l
o
c
a
t
i
o
n
2
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
b
u
i
l
d
i
n
g
_
h
a
l
f
_
d
a
m
a
g
e
_
s
m
o
k
e
_
l
o
c
a
t
i
o
n
s
(
)
 
{
            if let Some(handle) = rules.object_handle_by_id(ObjectCategory::Building, name) {
                let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
s
e
t
_
h
a
l
f
_
d
a
m
a
g
e
_
s
m
o
k
e
_
l
o
c
a
t
i
o
n
s
(
l
o
c
a
t
i
o
n
1
,
 
l
o
c
a
t
i
o
n
2
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
r
e
g
i
s
t
r
y
 
p
r
o
c
e
s
s
o
r
 
o
w
n
s
 
n
a
t
i
v
e
 
r
e
a
d
 
t
i
m
i
n
g
 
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
d
 
v
a
l
u
e
s
;
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
r
u
n
t
i
m
e
 
d
e
f
i
n
i
t
i
o
n
 
r
e
c
e
i
v
e
s
 
t
h
a
t
 
r
e
s
u
l
t
,
 
n
o
t
 
a
n
o
t
h
e
r
 
A
R
T
 
r
e
a
d
.
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
a
r
t
,
 
i
m
a
g
e
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
p
r
o
j
e
c
t
i
l
e
_
a
r
t
_
s
t
a
t
e
s
(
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
p
r
o
j
e
c
t
i
l
e
)
 
=
 
r
u
l
e
s
.
p
r
o
j
e
c
t
i
l
e
_
m
u
t
(
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
r
t
.
a
p
p
l
y
_
t
o
(
i
m
a
g
e
,
 
p
r
o
j
e
c
t
i
l
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
(
a
i
r
b
u
r
s
t
,
 
s
h
r
a
p
n
e
l
)
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
p
r
o
j
e
c
t
i
l
e
_
w
e
a
p
o
n
_
s
t
a
t
e
s
(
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
p
r
o
j
e
c
t
i
l
e
)
 
=
 
r
u
l
e
s
.
p
r
o
j
e
c
t
i
l
e
_
m
u
t
(
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
i
l
e
.
a
i
r
b
u
r
s
t
_
w
e
a
p
o
n
 
=
 
a
i
r
b
u
r
s
t
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
i
l
e
.
s
h
r
a
p
n
e
l
_
w
e
a
p
o
n
 
=
 
s
h
r
a
p
n
e
l
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
(
w
e
a
p
o
n
,
 
a
u
x
_
b
u
i
l
d
i
n
g
)
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
s
u
p
e
r
_
w
e
a
p
o
n
_
r
e
f
e
r
e
n
c
e
_
s
t
a
t
e
s
(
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
s
u
p
e
r
_
w
e
a
p
o
n
)
 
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
_
w
e
a
p
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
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
n
d
(
|
s
u
p
e
r
_
w
e
a
p
o
n
|
 
s
u
p
e
r
_
w
e
a
p
o
n
.
i
d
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
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
_
w
e
a
p
o
n
.
w
e
a
p
o
n
_
t
y
p
e
 
=
 
w
e
a
p
o
n
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
_
w
e
a
p
o
n
.
a
u
x
_
b
u
i
l
d
i
n
g
 
=
 
a
u
x
_
b
u
i
l
d
i
n
g
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
r
e
q
u
i
r
e
m
e
n
t
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
s
u
p
e
r
_
w
e
a
p
o
n
_
b
u
i
l
d
i
n
g
_
r
e
q
u
i
r
e
m
e
n
t
s
(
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
s
u
p
e
r
_
w
e
a
p
o
n
)
 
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
_
w
e
a
p
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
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
n
d
(
|
s
u
p
e
r
_
w
e
a
p
o
n
|
 
s
u
p
e
r
_
w
e
a
p
o
n
.
i
d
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
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
_
w
e
a
p
o
n
.
b
u
i
l
d
i
n
g
_
r
e
q
u
i
r
e
m
e
n
t
s
 
=
 
r
e
q
u
i
r
e
m
e
n
t
s
.
c
l
o
n
e
d
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
.
p
h
o
b
o
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
.
c
l
e
a
r
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
a
v
a
i
l
a
b
i
l
i
t
y
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
p
h
o
b
o
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
a
v
a
i
l
a
b
i
l
i
t
y
_
s
t
a
t
e
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
h
o
b
o
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
s
e
r
t
(
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
,
 
a
v
a
i
l
a
b
i
l
i
t
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
g
a
t
h
e
r
i
n
g
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
o
r
e
_
g
a
t
h
e
r
i
n
g
_
s
t
a
t
e
s
(
)
 
{
                if let Some(handle) = rules.type_handle_in_category(ObjectCategory::Vehicle, name) {
                    let unit = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
u
n
i
t
.
p
r
o
j
e
c
t
_
o
r
e
_
g
a
t
h
e
r
i
n
g
(
g
a
t
h
e
r
i
n
g
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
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
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
p
r
e
s
e
n
t
a
t
i
o
n
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
s
u
p
e
r
_
w
e
a
p
o
n
_
p
r
e
s
e
n
t
a
t
i
o
n
_
s
t
a
t
e
s
(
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
s
w
)
 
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
_
w
e
a
p
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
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
n
d
(
|
s
w
|
 
s
w
.
i
d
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
p
r
e
s
e
n
t
a
t
i
o
n
 
=
 
p
r
e
s
e
n
t
a
t
i
o
n
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
s
u
p
e
r
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
a
d
d
i
t
i
o
n
a
l
_
s
u
p
e
r
_
w
e
a
p
o
n
_
s
t
a
t
e
s
(
)
 
{
                if let Some(handle) = rules.type_handle_in_category(ObjectCategory::Building, name)
                {
                    let building = &mut rules.object_list[handle.0 as usize];
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
p
r
o
j
e
c
t
_
a
d
d
i
t
i
o
n
a
l
_
s
u
p
e
r
_
w
e
a
p
o
n
s
(
s
u
p
e
r
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
s
e
t
t
i
n
g
s
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
h
u
n
t
e
r
_
s
e
e
k
e
r
_
s
t
a
t
e
s
(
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
s
w
)
 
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
_
w
e
a
p
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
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
n
d
(
|
s
w
|
 
s
w
.
i
d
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
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
h
u
n
t
e
r
_
s
e
e
k
e
r
 
=
 
s
e
t
t
i
n
g
s
.
c
l
o
n
e
d
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
d
e
l
i
v
e
r
y
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
u
n
i
t
_
d
e
l
i
v
e
r
y
_
s
t
a
t
e
s
(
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
s
w
)
 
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
_
w
e
a
p
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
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
n
d
(
|
s
w
|
 
s
w
.
i
d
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
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
u
n
i
t
_
d
e
l
i
v
e
r
y
 
=
 
d
e
l
i
v
e
r
y
.
c
l
o
n
e
d
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
E
q
u
a
l
 
t
r
u
n
c
a
t
e
d
 
s
t
o
r
e
d
 
I
D
s
 
s
h
a
r
e
 
o
n
e
 
p
r
o
j
e
c
t
e
d
 
t
y
p
e
,
 
w
h
i
c
h
 
t
h
e
 
l
a
s
t
 
 
 
 
 
 
 
 
/
/
 
s
u
c
h
 
m
e
m
b
e
r
'
s
 
s
t
a
t
e
 
i
s
 
w
r
i
t
t
e
n
 
t
o
 
l
a
s
t
.
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
w
a
r
h
e
a
d
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
g
e
n
e
r
i
c
_
s
u
p
e
r
_
w
e
a
p
o
n
_
w
a
r
h
e
a
d
_
s
t
a
t
e
s
(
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
s
e
t
t
i
n
g
s
)
 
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
_
w
e
a
p
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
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
n
d
(
|
s
u
p
e
r
_
w
e
a
p
o
n
|
 
s
u
p
e
r
_
w
e
a
p
o
n
.
i
d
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
s
u
p
e
r
_
w
e
a
p
o
n
|
 
s
u
p
e
r
_
w
e
a
p
o
n
.
g
e
n
e
r
i
c
_
w
a
r
h
e
a
d
.
a
s
_
m
u
t
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
t
t
i
n
g
s
.
w
a
r
h
e
a
d
 
=
 
w
a
r
h
e
a
d
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
r
e
f
e
r
e
n
c
e
s
,
 
d
a
m
a
g
e
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
v
o
x
e
l
_
a
n
i
m
_
r
e
f
e
r
e
n
c
e
_
s
t
a
t
e
s
(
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
v
o
x
e
l
_
a
n
i
m
)
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
_
m
u
t
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
n
d
(
|
v
o
x
e
l
_
a
n
i
m
|
 
v
o
x
e
l
_
a
n
i
m
.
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
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
f
e
r
e
n
c
e
s
.
a
p
p
l
y
_
t
o
(
v
o
x
e
l
_
a
n
i
m
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
o
x
e
l
_
a
n
i
m
.
d
a
m
a
g
e
 
=
 
d
a
m
a
g
e
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
r
u
l
e
s
_
t
y
p
e
_
r
e
f
e
r
e
n
c
e
s
(
)
.
a
p
p
l
y
_
t
o
(
&
m
u
t
 
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
/
/
 
A
r
e
s
 
3
.
0
 
I
n
f
a
n
t
r
y
C
l
a
s
s
_
R
e
c
e
i
v
e
D
a
m
a
g
e
_
E
l
e
c
t
r
i
c
D
e
a
t
h
 
(
1
0
0
2
C
9
3
0
,
 
h
o
o
k
 
 
 
 
 
 
 
 
/
/
 
0
x
5
1
8
7
4
4
)
 
r
e
p
l
a
c
e
s
 
t
h
e
 
I
n
f
D
e
a
t
h
=
5
 
a
n
i
m
,
 
A
n
i
m
T
y
p
e
s
[
1
]
:
 
t
h
e
 
R
u
l
e
s
E
x
t
 
 
 
 
 
 
 
 
/
/
 
I
n
f
a
n
t
r
y
E
l
e
c
t
r
o
c
u
t
e
d
,
 
e
l
s
e
 
F
i
n
d
(
"
E
L
E
C
T
R
O
"
)
 
o
v
e
r
 
t
h
e
 
l
i
v
e
 
r
e
g
i
s
t
r
y
,
 
 
 
 
 
 
 
 
/
/
 
e
l
s
e
 
A
n
i
m
T
y
p
e
s
[
1
]
.
 
T
h
e
 
f
i
r
s
t
 
d
e
a
t
h
 
c
a
c
h
e
s
 
i
t
;
 
n
o
 
l
a
t
e
r
 
r
e
a
d
 
 
 
 
 
 
 
 
/
/
 
c
h
a
n
g
e
s
 
t
h
e
 
r
e
g
i
s
t
r
y
,
 
s
o
 
i
t
 
i
s
 
r
e
s
o
l
v
e
d
 
h
e
r
e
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
n
i
m
s
 
=
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
i
m
_
t
y
p
e
_
a
r
t
_
r
e
a
d
_
s
t
a
t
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
(
i
d
,
 
_
)
|
 
i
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
:
:
<
V
e
c
<
_
>
>
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
|
i
n
d
e
x
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
p
r
o
c
e
s
s
i
n
g
:
:
a
n
i
m
_
t
y
p
e
_
r
u
n
t
i
m
e
_
k
e
y
(
a
n
i
m
s
.
i
t
e
r
(
)
.
c
o
p
i
e
d
(
)
,
 
i
n
d
e
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
k
e
y
.
i
n
t
o
_
o
w
n
e
d
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
e
l
e
c
t
r
i
c
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
r
e
s
_
g
e
n
e
r
a
l
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
f
a
n
t
r
y
_
e
l
e
c
t
r
o
c
u
t
e
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
n
i
m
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
i
d
|
 
i
d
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
E
L
E
C
T
R
O
"
)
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
k
e
y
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
 
k
e
y
(
1
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
e
l
e
c
t
r
i
c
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
u
l
e
s
.
g
e
n
e
r
a
l
.
i
n
f
a
n
t
r
y
_
d
e
a
t
h
_
a
n
i
m
s
[
5
]
 
=
 
e
l
e
c
t
r
i
c
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
r
u
l
e
s
.
p
r
o
j
e
c
t
_
h
o
u
s
e
_
m
a
s
k
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
r
e
b
u
i
l
d
_
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
r
e
s
o
l
v
e
_
h
a
n
d
l
e
s
(
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
r
e
b
u
i
l
d
_
s
o
u
n
d
_
n
a
m
e
s
(
)
;
 
 
 
 
 
 
 
 
O
k
(
r
u
l
e
s
)
 
 
 
 
}
 
 
 
 
/
/
/
 
D
e
r
i
v
e
 
e
v
e
r
y
 
t
y
p
e
'
s
 
[
`
H
o
u
s
e
M
a
s
k
s
`
]
 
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
 
c
u
r
r
e
n
t
 
C
o
u
n
t
r
y
 
 
 
 
/
/
/
 
r
e
g
i
s
t
r
y
.
 
T
h
e
 
R
u
l
e
s
 
b
u
i
l
d
 
a
n
d
 
[
`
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
c
o
u
n
t
r
y
_
s
i
d
e
_
p
r
o
j
e
c
t
i
o
n
`
]
 
 
 
 
/
/
/
 
a
r
e
 
t
h
e
 
r
e
g
i
s
t
r
y
'
s
 
o
n
l
y
 
w
r
i
t
e
r
s
,
 
a
n
d
 
b
o
t
h
 
e
n
d
 
h
e
r
e
.
 
 
 
 
f
n
 
p
r
o
j
e
c
t
_
h
o
u
s
e
_
m
a
s
k
s
(
&
m
u
t
 
s
e
l
f
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
a
s
k
s
:
 
V
e
c
<
H
o
u
s
e
M
a
s
k
s
>
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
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
o
b
j
e
c
t
|
 
H
o
u
s
e
M
a
s
k
s
:
:
d
e
r
i
v
e
(
o
b
j
e
c
t
,
 
s
e
l
f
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
 
 
 
 
 
 
 
 
f
o
r
 
(
o
b
j
e
c
t
,
 
m
a
s
k
s
)
 
i
n
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
.
i
t
e
r
_
m
u
t
(
)
.
z
i
p
(
m
a
s
k
s
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
h
o
u
s
e
_
m
a
s
k
s
(
m
a
s
k
s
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
 
`
i
d
s
`
 
w
h
o
s
e
 
T
y
p
e
 
h
a
s
 
a
n
 
o
b
j
e
c
t
 
o
f
 
`
c
a
t
e
g
o
r
y
`
.
 
T
h
e
 
o
r
d
e
r
e
d
 
R
u
l
e
s
 
 
 
 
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
o
r
 
a
l
l
o
c
a
t
e
s
 
a
 
T
y
p
e
 
f
o
r
 
e
a
c
h
 
t
o
k
e
n
 
i
t
s
 
f
a
c
t
o
r
y
 
m
i
s
s
e
s
,
 
a
n
d
 
 
 
 
/
/
/
 
n
a
t
i
v
e
 
k
e
e
p
s
 
i
t
 
i
n
 
t
h
e
 
l
i
s
t
;
 
V
E
R
A
'
s
 
p
r
o
j
e
c
t
i
o
n
 
b
u
i
l
d
s
 
n
o
 
o
b
j
e
c
t
 
f
o
r
 
 
 
 
/
/
/
 
s
o
m
e
 
o
f
 
t
h
e
m
 
(
a
 
t
o
k
e
n
 
w
i
t
h
 
s
u
r
r
o
u
n
d
i
n
g
 
s
p
a
c
e
s
)
 
a
n
d
 
d
r
o
p
s
 
t
h
e
m
 
h
e
r
e
,
 
a
n
 
 
 
 
/
/
/
 
a
p
p
r
o
v
e
d
 
e
x
c
l
u
s
i
o
n
 
t
h
a
t
 
r
e
t
a
i
l
 
n
e
v
e
r
 
r
e
a
c
h
e
s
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
 
i
d
s
_
w
i
t
h
_
o
b
j
e
c
t
s
(
&
s
e
l
f
,
 
i
d
s
:
 
&
[
S
t
r
i
n
g
]
,
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
)
 
-
>
 
V
e
c
<
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
i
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
f
i
l
t
e
r
(
|
i
d
|
 
s
e
l
f
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
c
o
n
t
a
i
n
s
(
c
a
t
e
g
o
r
y
,
 
i
d
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
c
l
o
n
e
d
(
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
 
R
e
s
o
l
v
e
d
 
c
o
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
-
y
a
r
d
 
t
y
p
e
s
 
i
n
 
t
h
e
 
o
r
d
e
r
 
r
e
a
d
 
f
r
o
m
 
`
[
A
I
]
 
B
u
i
l
d
C
o
n
s
t
=
`
.
 
 
 
 
p
u
b
 
f
n
 
b
u
i
l
d
_
c
o
n
s
t
_
t
y
p
e
s
(
&
s
e
l
f
)
 
-
>
 
&
[
S
t
r
i
n
g
]
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
b
u
i
l
d
_
c
o
n
s
t
_
t
y
p
e
s
 
 
 
 
}
 
 
 
 
/
/
/
 
S
e
t
 
t
h
e
 
o
r
d
e
r
e
d
 
l
i
s
t
 
a
n
d
 
i
t
s
 
p
e
r
-
b
u
i
l
d
i
n
g
 
m
e
m
b
e
r
s
h
i
p
 
t
o
g
e
t
h
e
r
.
 
 
 
 
p
u
b
(
i
n
 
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
)
 
f
n
 
s
e
t
_
b
u
i
l
d
_
c
o
n
s
t
_
t
y
p
e
s
(
&
m
u
t
 
s
e
l
f
,
 
i
d
s
:
 
&
[
S
t
r
i
n
g
]
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
b
u
i
l
d
_
c
o
n
s
t
_
t
y
p
e
s
 
=
 
s
e
l
f
.
i
d
s
_
w
i
t
h
_
o
b
j
e
c
t
s
(
i
d
s
,
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
)
;
 
 
 
 
 
 
 
 
f
o
r
 
o
b
j
e
c
t
 
i
n
 
&
m
u
t
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
u
i
l
d
_
c
o
n
s
t
_
e
l
i
g
i
b
l
e
 
=
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
i
d
 
i
n
 
&
s
e
l
f
.
b
u
i
l
d
_
c
o
n
s
t
_
t
y
p
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
`
i
d
s
_
w
i
t
h
_
o
b
j
e
c
t
s
`
 
k
e
p
t
 
o
n
l
y
 
i
d
s
 
t
h
i
s
 
i
n
d
e
x
 
h
o
l
d
s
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
h
a
n
d
l
e
)
 
=
 
s
e
l
f
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
,
 
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
.
b
u
i
l
d
_
c
o
n
s
t
_
e
l
i
g
i
b
l
e
 
=
 
t
r
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
t
y
p
e
 
s
o
u
n
d
 
r
e
a
d
e
r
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
 
s
t
a
r
t
u
p
-
s
e
l
e
c
t
e
d
 
 
 
 
/
/
/
 
S
O
U
N
D
M
D
 
r
e
g
i
s
t
r
y
.
 
T
h
e
 
p
r
o
c
e
s
s
e
d
 
p
r
o
j
e
c
t
i
o
n
 
r
e
t
a
i
n
s
 
o
n
l
y
 
p
a
s
s
e
s
 
w
h
e
r
e
 
 
 
 
/
/
/
 
e
a
c
h
 
t
y
p
e
 
e
x
i
s
t
e
d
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
u
r
r
e
n
t
-
I
D
 
r
e
t
e
n
t
i
o
n
 
o
r
d
e
r
.
 
 
 
 
/
/
/
 
T
y
p
e
 
d
e
f
a
u
l
t
s
 
a
n
d
 
R
u
l
e
s
+
2
0
8
 
s
t
a
r
t
 
a
t
 
-
1
;
 
[
A
u
d
i
o
V
i
s
u
a
l
]
 
o
w
n
s
 
t
h
e
 
l
a
t
t
e
r
.
 
 
 
 
p
u
b
 
f
n
 
b
i
n
d
_
t
y
p
e
_
s
o
u
n
d
_
r
e
f
e
r
e
n
c
e
s
<
'
a
>
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
s
o
u
r
c
e
:
 
i
m
p
l
 
I
n
t
o
<
S
o
u
n
d
R
e
f
e
r
e
n
c
e
S
o
u
r
c
e
<
'
a
>
>
,
 
 
 
 
 
 
 
 
s
o
u
n
d
s
:
 
&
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
s
o
u
n
d
_
i
n
i
:
:
S
o
u
n
d
R
e
g
i
s
t
r
y
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
o
u
r
c
e
 
=
 
s
o
u
r
c
e
.
i
n
t
o
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
i
 
=
 
s
o
u
r
c
e
.
i
n
i
(
)
;
 
 
 
 
 
 
 
 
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
6
6
9
4
2
3
.
.
6
6
9
4
B
6
,
 
i
n
 
n
a
t
i
v
e
 
o
p
e
n
/
c
l
o
s
e
 
r
e
a
d
 
o
r
d
e
r
.
 
T
h
e
 
 
 
 
 
 
 
 
/
/
 
p
r
o
c
e
s
s
e
d
 
s
e
c
t
i
o
n
 
a
l
r
e
a
d
y
 
o
w
n
s
 
t
h
e
 
r
e
a
c
h
e
d
 
R
u
l
e
s
 
p
a
s
s
 
h
i
s
t
o
r
y
.
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
g
u
i
_
o
p
e
n
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
G
U
I
O
p
e
n
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
g
u
i
_
c
l
o
s
e
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
G
U
I
C
l
o
s
e
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
d
i
s
k
_
l
a
s
e
r
_
c
h
a
r
g
e
_
u
p
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
D
i
s
k
L
a
s
e
r
C
h
a
r
g
e
U
p
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
c
r
e
a
t
e
_
u
n
i
t
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
C
r
e
a
t
e
U
n
i
t
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
c
r
e
a
t
e
_
i
n
f
a
n
t
r
y
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
C
r
e
a
t
e
I
n
f
a
n
t
r
y
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
c
r
e
a
t
e
_
a
i
r
c
r
a
f
t
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
C
r
e
a
t
e
A
i
r
c
r
a
f
t
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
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
6
6
A
7
6
3
.
.
6
6
A
9
7
3
,
 
i
n
 
n
a
t
i
v
e
 
r
e
a
d
 
o
r
d
e
r
 
f
o
r
 
t
h
e
s
e
 
b
o
u
n
d
 
f
i
e
l
d
s
.
 
U
s
e
 
t
h
e
 
s
a
m
e
 
f
i
x
e
d
 
 
 
 
 
 
 
 
/
/
 
r
e
g
i
s
t
r
y
 
a
n
d
 
h
i
s
t
o
r
y
-
a
w
a
r
e
 
r
e
a
d
e
r
 
a
s
 
e
v
e
r
y
 
o
t
h
e
r
 
b
o
u
n
d
 
V
o
c
 
I
D
.
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
g
a
m
e
_
c
l
o
s
e
d
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
G
a
m
e
C
l
o
s
e
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
i
n
c
o
m
i
n
g
_
m
e
s
s
a
g
e
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
I
n
c
o
m
i
n
g
M
e
s
s
a
g
e
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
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
c
h
a
r
_
t
y
p
e
d
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
M
e
s
s
a
g
e
C
h
a
r
T
y
p
e
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
y
s
t
e
m
_
e
r
r
o
r
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
y
s
t
e
m
E
r
r
o
r
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
o
p
t
i
o
n
s
_
c
h
a
n
g
e
d
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
O
p
t
i
o
n
s
C
h
a
n
g
e
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
g
a
m
e
_
f
o
r
m
i
n
g
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
G
a
m
e
F
o
r
m
i
n
g
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
p
l
a
y
e
r
_
l
e
f
t
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
P
l
a
y
e
r
L
e
f
t
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
p
l
a
y
e
r
_
j
o
i
n
e
d
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
P
l
a
y
e
r
J
o
i
n
e
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
a
i
r
s
t
r
i
k
e
_
a
b
o
r
t
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
A
i
r
s
t
r
i
k
e
A
b
o
r
t
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
a
i
r
s
t
r
i
k
e
_
a
t
t
a
c
k
_
v
o
i
c
e
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
A
i
r
s
t
r
i
k
e
A
t
t
a
c
k
V
o
i
c
e
"
,
 
N
o
n
e
)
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
g
a
t
e
_
s
o
u
n
d
s
 
=
 
[
"
G
a
t
e
D
o
w
n
"
,
 
"
G
a
t
e
U
p
"
]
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
k
e
y
,
 
N
o
n
e
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
l
e
a
v
e
_
b
i
o
_
r
e
a
c
t
o
r
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
L
e
a
v
e
B
i
o
R
e
a
c
t
o
r
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
e
n
t
e
r
_
b
i
o
_
r
e
a
c
t
o
r
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
E
n
t
e
r
B
i
o
R
e
a
c
t
o
r
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
e
n
t
e
r
_
g
r
i
n
d
e
r
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
E
n
t
e
r
G
r
i
n
d
e
r
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
i
n
k
i
n
g
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
i
n
k
i
n
g
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
c
o
r
e
_
a
n
i
m
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
c
o
r
e
A
n
i
m
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
c
o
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
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
C
o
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
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
b
u
i
l
d
i
n
g
_
a
b
a
n
d
o
n
e
d
_
s
o
u
n
d
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
B
u
i
l
d
i
n
g
A
b
a
n
d
o
n
e
d
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
b
u
i
l
d
i
n
g
_
d
a
m
a
g
e
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
B
u
i
l
d
i
n
g
D
a
m
a
g
e
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
b
u
i
l
d
i
n
g
_
r
e
p
a
i
r
e
d
_
s
o
u
n
d
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
B
u
i
l
d
i
n
g
R
e
p
a
i
r
e
d
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
p
y
_
p
l
a
n
e
_
c
a
m
e
r
a
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
p
y
P
l
a
n
e
C
a
m
e
r
a
"
,
 
N
o
n
e
)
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
a
r
e
s
_
d
e
c
l
o
a
k
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
a
r
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
D
e
c
l
o
a
k
S
o
u
n
d
"
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
t
o
p
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
t
o
p
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
g
u
a
r
d
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
G
u
a
r
d
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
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
6
6
A
A
C
0
.
.
6
6
A
B
5
3
:
 
f
i
x
e
d
 
p
r
o
c
e
s
s
 
c
a
t
a
l
o
g
,
 
e
x
a
c
t
 
k
e
y
s
 
a
n
d
 
 
 
 
 
 
 
 
/
/
 
c
u
r
r
e
n
t
-
I
D
 
r
e
t
e
n
t
i
o
n
 
a
c
r
o
s
s
 
t
h
e
 
e
x
i
s
t
i
n
g
 
p
r
o
c
e
s
s
e
d
 
r
e
a
d
 
h
i
s
t
o
r
y
.
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
r
a
d
a
r
_
o
n
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
R
a
d
a
r
O
n
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
r
a
d
a
r
_
o
f
f
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
R
a
d
a
r
O
f
f
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
m
o
v
i
e
_
o
n
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
M
o
v
i
e
O
n
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
m
o
v
i
e
_
o
f
f
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
M
o
v
i
e
O
f
f
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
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
6
6
A
4
E
F
.
.
6
6
A
5
8
2
 
s
h
a
r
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
n
e
d
 
f
i
x
e
d
-
c
a
t
a
l
o
g
 
r
e
a
d
e
r
.
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
p
y
_
s
a
t
_
a
c
t
i
v
a
t
i
o
n
_
s
o
u
n
d
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
p
y
S
a
t
A
c
t
i
v
a
t
i
o
n
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
p
y
_
s
a
t
_
d
e
a
c
t
i
v
a
t
i
o
n
_
s
o
u
n
d
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
p
y
S
a
t
D
e
a
c
t
i
v
a
t
i
o
n
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
v
o
i
c
e
_
i
f
v
_
r
e
p
a
i
r
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
I
F
V
R
e
p
a
i
r
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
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
 
R
e
a
d
A
u
d
i
o
V
i
s
u
a
l
 
o
r
d
e
r
:
 
S
t
a
r
t
6
6
9
6
C
0
,
 
E
n
d
6
6
9
7
0
A
,
 
A
d
d
6
6
9
B
2
5
.
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
p
r
o
c
e
s
s
e
d
 
s
e
c
t
i
o
n
 
o
w
n
s
 
p
a
s
s
 
h
i
s
t
o
r
y
;
 
t
h
e
 
f
i
x
e
d
 
c
a
t
a
l
o
g
 
o
w
n
s
 
I
D
s
.
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
t
a
r
t
_
p
l
a
n
n
i
n
g
_
m
o
d
e
_
s
o
u
n
d
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
t
a
r
t
P
l
a
n
n
i
n
g
M
o
d
e
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
e
n
d
_
p
l
a
n
n
i
n
g
_
m
o
d
e
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
E
n
d
P
l
a
n
n
i
n
g
M
o
d
e
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
a
d
d
_
p
l
a
n
n
i
n
g
_
m
o
d
e
_
c
o
m
m
a
n
d
_
s
o
u
n
d
 
=
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
A
d
d
P
l
a
n
n
i
n
g
M
o
d
e
C
o
m
m
a
n
d
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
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
6
6
9
B
A
8
,
 
a
f
t
e
r
 
A
d
d
6
6
9
B
2
5
 
i
n
 
t
h
e
 
s
a
m
e
 
A
u
d
i
o
V
i
s
u
a
l
 
p
a
s
s
.
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
p
l
a
c
e
_
b
e
a
c
o
n
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
P
l
a
c
e
B
e
a
c
o
n
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
t
i
m
e
_
w
a
r
p
_
o
u
t
_
s
o
u
n
d
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
L
e
t
s
D
o
T
h
e
T
i
m
e
W
a
r
p
O
u
t
A
g
a
i
n
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
t
i
m
e
_
w
a
r
p
_
i
n
_
s
o
u
n
d
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
L
e
t
s
D
o
T
h
e
T
i
m
e
W
a
r
p
I
n
A
g
a
i
n
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
c
h
e
e
r
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
C
h
e
e
r
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
c
a
t
t
e
r
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
c
a
t
t
e
r
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
c
o
l
d
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
c
o
l
d
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
/
/
 
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
A
u
d
i
o
V
i
s
u
a
l
6
6
A
D
2
4
.
.
6
6
A
D
5
6
:
 
R
e
a
d
S
t
r
i
n
g
1
2
8
 
t
h
e
n
 
 
 
 
 
 
 
 
/
/
 
V
o
c
F
i
n
d
7
5
1
4
D
0
;
 
u
n
k
n
o
w
n
 
l
a
t
e
r
 
p
a
s
s
e
s
 
r
e
t
a
i
n
 
t
h
e
 
p
r
e
v
i
o
u
s
 
r
e
s
o
l
v
e
d
 
I
D
.
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
g
e
n
e
r
i
c
_
c
l
i
c
k
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
G
e
n
e
r
i
c
C
l
i
c
k
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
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
 
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
A
u
d
i
o
V
i
s
u
a
l
6
6
9
C
E
2
.
.
6
6
9
D
6
8
 
r
e
s
o
l
v
e
s
 
 
 
 
 
 
 
 
/
/
 
+
2
2
8
/
+
2
2
C
 
t
h
r
o
u
g
h
 
R
e
a
d
S
t
r
i
n
g
1
2
8
/
V
o
c
F
i
n
d
7
5
1
4
D
0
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
l
y
 
o
f
 
 
 
 
 
 
 
 
/
/
 
R
e
a
d
G
e
n
e
r
a
l
.
 
R
e
u
s
e
 
t
h
e
 
f
i
x
e
d
-
c
a
t
a
l
o
g
/
p
a
s
s
-
h
i
s
t
o
r
y
 
o
w
n
e
r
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
 
 
 
 
 
 
 
 
/
/
 
i
n
v
a
l
i
d
 
l
a
t
e
r
 
r
e
a
d
s
 
r
e
t
a
i
n
i
n
g
 
t
h
e
i
r
 
p
r
e
v
i
o
u
s
 
I
D
s
 
(
c
t
o
r
6
6
5
9
6
A
/
7
0
=
-
1
)
.
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
u
p
g
r
a
d
e
_
v
e
t
e
r
a
n
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
U
p
g
r
a
d
e
V
e
t
e
r
a
n
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
.
u
p
g
r
a
d
e
_
e
l
i
t
e
_
s
o
u
n
d
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
U
p
g
r
a
d
e
E
l
i
t
e
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
/
/
 
W
e
a
p
o
n
T
y
p
e
C
l
a
s
s
:
:
R
e
a
d
I
N
I
 
@
 
`
0
x
0
0
7
7
2
0
8
0
`
 
c
a
l
l
s
 
 
 
 
 
 
 
 
/
/
 
C
C
I
N
I
C
l
a
s
s
:
:
R
e
a
d
S
o
u
n
d
L
i
s
t
 
@
 
`
0
x
0
0
5
2
5
4
3
0
`
 
f
o
r
 
R
e
p
o
r
t
/
D
o
w
n
R
e
p
o
r
t
 
a
t
 
 
 
 
 
 
 
 
/
/
 
`
0
x
0
0
7
7
2
3
9
4
`
/
`
0
x
0
0
7
7
2
4
1
A
`
;
 
u
s
e
 
i
t
s
 
s
h
a
r
e
d
 
c
a
t
a
l
o
g
/
l
i
s
t
 
o
w
n
e
r
.
 
 
 
 
 
 
 
 
f
o
r
 
w
e
a
p
o
n
 
i
n
 
&
m
u
t
 
s
e
l
f
.
w
e
a
p
o
n
_
t
y
p
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
c
t
i
o
n
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
&
w
e
a
p
o
n
.
i
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
r
e
p
o
r
t
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
R
e
p
o
r
t
"
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
d
o
w
n
_
r
e
p
o
r
t
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
D
o
w
n
R
e
p
o
r
t
"
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
W
e
a
p
o
n
T
y
p
e
E
x
t
 
L
o
a
d
F
r
o
m
I
N
I
F
i
l
e
1
0
0
5
5
5
2
0
:
 
N
u
l
l
a
b
l
e
I
d
x
<
V
o
c
>
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
1
0
0
0
E
9
D
0
 
r
e
a
d
s
 
o
f
 
t
h
e
 
c
u
s
t
o
m
 
I
v
a
n
 
b
o
m
b
'
s
 
t
w
o
 
c
u
e
s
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
r
e
s
_
i
v
a
n
_
b
o
m
b
.
t
i
c
k
i
n
g
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
a
r
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
I
v
a
n
B
o
m
b
.
T
i
c
k
i
n
g
S
o
u
n
d
"
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
r
e
s
_
i
v
a
n
_
b
o
m
b
.
a
t
t
a
c
h
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
a
r
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
I
v
a
n
B
o
m
b
.
A
t
t
a
c
h
S
o
u
n
d
"
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
s
w
 
i
n
 
s
e
l
f
.
s
u
p
e
r
_
w
e
a
p
o
n
s
.
v
a
l
u
e
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
c
t
i
o
n
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
&
s
w
.
i
d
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
S
W
T
y
p
e
E
x
t
:
:
L
o
a
d
F
r
o
m
I
N
I
1
0
0
3
3
5
2
2
 
-
>
 
N
u
l
l
a
b
l
e
I
d
x
<
V
o
c
>
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
1
0
0
0
E
9
D
0
:
 
s
u
c
c
e
s
s
f
u
l
 
n
a
m
e
s
/
n
o
n
e
 
s
e
t
 
p
r
e
s
e
n
c
e
;
 
u
n
k
n
o
w
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
t
a
i
n
s
.
 
R
e
a
d
 
a
g
a
i
n
s
t
 
f
i
x
e
d
 
S
O
U
N
D
M
D
,
 
i
n
 
r
u
l
e
s
-
p
a
s
s
 
o
r
d
e
r
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
p
r
e
s
e
n
t
a
t
i
o
n
.
s
o
u
n
d
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
c
t
i
o
n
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
a
r
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
W
.
S
o
u
n
d
"
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
1
0
0
3
3
5
3
8
:
 
S
W
.
A
c
t
i
v
a
t
i
o
n
S
o
u
n
d
,
 
t
h
e
 
s
a
m
e
 
N
u
l
l
a
b
l
e
I
d
x
<
V
o
c
>
 
r
e
a
d
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
p
r
e
s
e
n
t
a
t
i
o
n
.
a
c
t
i
v
a
t
i
o
n
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
a
r
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
W
.
A
c
t
i
v
a
t
i
o
n
S
o
u
n
d
"
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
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
6
C
E
B
7
4
.
.
6
C
E
B
D
8
 
k
e
e
p
s
 
e
a
c
h
 
c
u
r
r
e
n
t
 
V
o
c
 
I
D
 
w
h
e
n
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
R
e
a
d
S
t
r
i
n
g
1
2
8
 
o
r
 
F
i
n
d
I
n
d
e
x
7
5
1
4
D
0
 
f
i
n
d
s
 
n
o
 
r
e
p
l
a
c
e
m
e
n
t
.
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
s
p
e
c
i
a
l
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
p
e
c
i
a
l
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
s
t
a
r
t
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
t
a
r
t
S
o
u
n
d
"
,
 
N
o
n
e
)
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
d
e
l
i
v
e
r
y
)
 
=
 
s
w
.
u
n
i
t
_
d
e
l
i
v
e
r
y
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
r
e
s
 
N
u
l
l
a
b
l
e
I
d
x
<
V
o
c
C
l
a
s
s
>
:
 
u
n
k
n
o
w
n
 
r
e
t
a
i
n
s
 
t
h
e
 
p
r
e
v
i
o
u
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
s
o
l
v
e
d
 
c
u
e
;
 
a
n
 
e
x
p
l
i
c
i
t
 
n
o
n
e
 
s
e
n
t
i
n
e
l
 
c
l
e
a
r
s
 
i
t
.
 
T
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
t
a
i
n
e
d
 
t
y
p
e
 
I
N
I
 
o
w
n
s
 
t
h
e
 
o
r
d
e
r
e
d
 
r
e
a
d
 
h
i
s
t
o
r
y
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
l
i
v
e
r
y
.
a
c
t
i
v
a
t
i
o
n
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
a
r
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
W
.
A
c
t
i
v
a
t
i
o
n
S
o
u
n
d
"
)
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
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
W
a
r
h
e
a
d
T
y
p
e
E
x
t
 
R
e
a
d
I
N
I
1
0
0
5
1
D
8
0
:
 
D
i
e
S
o
u
n
d
.
O
v
e
r
r
i
d
e
/
V
o
i
c
e
D
i
e
.
O
v
e
r
r
i
d
e
 
 
 
 
 
 
 
 
/
/
 
a
r
e
 
N
u
l
l
a
b
l
e
I
d
x
<
V
o
c
>
 
1
0
0
0
E
9
D
0
 
r
e
a
d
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
 
f
i
x
e
d
 
S
O
U
N
D
M
D
.
 
 
 
 
 
 
 
 
f
o
r
 
w
a
r
h
e
a
d
 
i
n
 
&
m
u
t
 
s
e
l
f
.
w
a
r
h
e
a
d
_
t
y
p
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
c
t
i
o
n
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
&
w
a
r
h
e
a
d
.
i
d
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
r
e
s
)
 
=
 
w
a
r
h
e
a
d
.
a
r
e
s
_
r
u
l
e
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
.
c
o
m
b
a
t
_
m
u
t
(
)
.
b
i
n
d
_
s
o
u
n
d
_
o
v
e
r
r
i
d
e
s
(
s
e
c
t
i
o
n
,
 
s
o
u
n
d
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
t
y
p
e
_
a
r
r
a
y
_
i
n
d
i
c
e
s
 
=
 
&
s
e
l
f
.
t
y
p
e
_
a
r
r
a
y
_
i
n
d
i
c
e
s
;
 
 
 
 
 
 
 
 
f
o
r
 
o
b
j
e
c
t
 
i
n
 
&
m
u
t
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
c
t
i
o
n
 
=
 
m
a
t
c
h
 
s
o
u
r
c
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
u
n
d
R
e
f
e
r
e
n
c
e
S
o
u
r
c
e
:
:
P
r
o
c
e
s
s
e
d
(
p
r
o
c
e
s
s
e
d
)
 
=
>
 
t
y
p
e
_
a
r
r
a
y
_
i
n
d
i
c
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
,
 
&
o
b
j
e
c
t
.
i
d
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
i
n
d
e
x
|
 
p
r
o
c
e
s
s
e
d
.
t
e
c
h
n
o
_
t
y
p
e
_
r
e
a
d
_
s
e
c
t
i
o
n
(
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
,
 
i
n
d
e
x
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
u
n
d
R
e
f
e
r
e
n
c
e
S
o
u
r
c
e
:
:
F
i
x
t
u
r
e
(
i
n
i
)
 
=
>
 
i
n
i
.
s
e
c
t
i
o
n
(
&
o
b
j
e
c
t
.
i
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
s
c
a
l
a
r
_
s
o
u
n
d
_
r
e
f
e
r
e
n
c
e
s
(
s
e
c
t
i
o
n
,
 
s
o
u
n
d
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
d
e
p
l
o
y
_
v
o
i
c
e
_
r
e
f
e
r
e
n
c
e
s
(
s
e
c
t
i
o
n
,
 
s
o
u
n
d
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
o
r
d
e
r
_
v
o
i
c
e
_
r
e
f
e
r
e
n
c
e
s
(
s
e
c
t
i
o
n
,
 
s
o
u
n
d
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
v
o
i
c
e
_
s
e
l
e
c
t
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
S
e
l
e
c
t
"
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
v
o
i
c
e
_
s
e
l
e
c
t
_
e
n
s
l
a
v
e
d
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
S
e
l
e
c
t
E
n
s
l
a
v
e
d
"
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
v
o
i
c
e
_
s
e
l
e
c
t
_
d
e
a
c
t
i
v
a
t
e
d
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
S
e
l
e
c
t
D
e
a
c
t
i
v
a
t
e
d
"
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
m
o
v
e
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
M
o
v
e
S
o
u
n
d
"
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
v
o
i
c
e
_
s
p
e
c
i
a
l
_
a
t
t
a
c
k
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
S
p
e
c
i
a
l
A
t
t
a
c
k
"
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
v
o
i
c
e
_
f
e
e
d
b
a
c
k
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
F
e
e
d
b
a
c
k
"
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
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
o
b
j
e
c
t
_
t
y
p
e
:
:
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
u
i
l
d
u
p
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
B
u
i
l
d
u
p
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
B
u
i
l
d
i
n
g
T
y
p
e
4
6
0
8
8
F
/
4
6
0
8
D
D
 
r
e
a
d
 
W
o
r
k
i
n
g
S
o
u
n
d
 
(
+
0
x
E
8
0
)
 
a
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
N
o
t
W
o
r
k
i
n
g
S
o
u
n
d
 
(
+
0
x
E
8
4
)
 
t
h
e
 
s
a
m
e
 
w
a
y
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
w
o
r
k
i
n
g
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
W
o
r
k
i
n
g
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
n
o
t
_
w
o
r
k
i
n
g
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
N
o
t
W
o
r
k
i
n
g
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
s
i
n
k
i
n
g
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
S
i
n
k
i
n
g
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
v
o
i
c
e
_
s
i
n
k
i
n
g
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
S
i
n
k
i
n
g
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
e
c
h
n
o
T
y
p
e
7
1
2
F
E
C
 
r
e
a
d
s
 
V
o
i
c
e
F
a
l
l
i
n
g
 
(
+
0
x
5
4
C
)
 
t
h
e
 
s
a
m
e
 
w
a
y
.
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
v
o
i
c
e
_
f
a
l
l
i
n
g
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
F
a
l
l
i
n
g
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
I
n
f
a
n
t
r
y
T
y
p
e
5
2
4
1
9
3
 
r
e
a
d
s
 
V
o
i
c
e
C
o
m
m
e
n
t
 
(
+
0
x
E
8
8
)
 
t
h
r
o
u
g
h
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
R
e
a
d
S
o
u
n
d
L
i
s
t
5
2
5
4
3
0
;
 
n
o
 
o
t
h
e
r
 
t
y
p
e
 
c
l
a
s
s
 
r
e
a
d
s
 
t
h
e
 
k
e
y
.
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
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
o
b
j
e
c
t
_
t
y
p
e
:
:
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
I
n
f
a
n
t
r
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
v
o
i
c
e
_
c
o
m
m
e
n
t
 
=
 
s
e
c
t
i
o
n
.
m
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
V
e
c
:
:
n
e
w
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
s
o
u
n
d
_
l
i
s
t
(
s
e
c
t
i
o
n
,
 
"
V
o
i
c
e
C
o
m
m
e
n
t
"
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
e
c
h
n
o
T
y
p
e
7
1
3
3
B
A
 
r
e
a
d
s
 
T
u
r
r
e
t
R
o
t
a
t
e
S
o
u
n
d
 
(
+
0
x
5
6
0
)
 
t
h
r
o
u
g
h
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
R
e
a
d
S
t
r
i
n
g
1
2
8
 
a
n
d
 
V
o
c
7
5
1
4
D
0
 
f
o
r
 
e
v
e
r
y
 
t
e
c
h
n
o
 
t
y
p
e
;
 
t
h
e
 
k
e
y
 
i
s
 
n
o
t
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
a
t
e
g
o
r
y
-
g
a
t
e
d
 
e
v
e
n
 
t
h
o
u
g
h
 
o
n
l
y
 
b
u
i
l
d
i
n
g
s
 
c
o
n
s
u
m
e
 
i
t
.
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
t
u
r
r
e
t
_
r
o
t
a
t
e
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
T
u
r
r
e
t
R
o
t
a
t
e
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
e
c
h
n
o
T
y
p
e
7
1
3
8
D
1
/
7
1
3
9
0
D
 
r
e
a
d
 
A
c
t
i
v
a
t
e
S
o
u
n
d
 
(
+
0
x
5
A
8
)
 
a
n
d
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
D
e
a
c
t
i
v
a
t
e
S
o
u
n
d
 
(
+
0
x
5
A
C
)
 
t
h
e
 
s
a
m
e
 
w
a
y
,
 
f
o
r
 
e
v
e
r
y
 
t
e
c
h
n
o
 
t
y
p
e
.
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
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
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
A
c
t
i
v
a
t
e
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
d
e
a
c
t
i
v
a
t
e
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
D
e
a
c
t
i
v
a
t
e
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
O
b
j
e
c
t
T
y
p
e
5
F
9
3
C
1
 
r
e
a
d
s
 
A
m
b
i
e
n
t
S
o
u
n
d
 
(
+
0
x
1
F
4
)
 
t
h
e
 
s
a
m
e
 
w
a
y
,
 
f
o
r
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
e
v
e
r
y
 
o
b
j
e
c
t
 
t
y
p
e
.
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
a
m
b
i
e
n
t
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
e
c
t
i
o
n
|
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
A
m
b
i
e
n
t
S
o
u
n
d
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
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
o
b
j
e
c
t
_
t
y
p
e
:
:
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
I
n
f
a
n
t
r
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
I
n
f
a
n
t
r
y
5
2
4
4
0
B
 
t
h
e
n
5
2
4
4
4
7
:
 
m
i
s
s
i
n
g
/
e
m
p
t
y
/
u
n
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
 
n
a
m
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
k
e
e
p
 
t
h
e
 
p
r
i
o
r
 
s
i
g
n
e
d
 
I
D
 
a
c
r
o
s
s
 
t
h
e
 
e
x
i
s
t
i
n
g
 
p
r
o
c
e
s
s
e
d
 
p
a
s
s
e
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
e
n
t
e
r
_
w
a
t
e
r
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
E
n
t
e
r
W
a
t
e
r
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
l
e
a
v
e
_
w
a
t
e
r
_
s
o
u
n
d
 
=
 
s
e
c
t
i
o
n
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
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
s
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
L
e
a
v
e
W
a
t
e
r
S
o
u
n
d
"
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
R
e
a
d
S
e
q
u
e
n
c
e
D
a
t
a
 
(
`
0
x
0
0
5
2
4
0
3
F
`
)
 
r
e
s
o
l
v
e
s
 
e
a
c
h
 
p
a
i
r
 
t
h
r
o
u
g
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
V
o
c
C
l
a
s
s
:
:
F
i
n
d
B
y
N
a
m
e
 
(
`
0
x
0
0
7
5
1
4
D
0
`
,
 
f
i
r
s
t
 
_
s
t
r
c
m
p
i
 
m
a
t
c
h
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
s
e
q
u
e
n
c
e
_
s
o
u
n
d
s
(
s
o
u
n
d
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
b
u
i
l
d
_
s
o
u
n
d
_
n
a
m
e
s
(
)
;
 
 
 
 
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
 
b
i
n
d
_
t
e
r
r
a
i
n
_
t
y
p
e
_
s
o
u
n
d
_
r
e
f
e
r
e
n
c
e
s
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
:
 
&
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
s
,
 
 
 
 
 
 
 
 
s
o
u
n
d
s
:
 
&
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
s
o
u
n
d
_
i
n
i
:
:
S
o
u
n
d
R
e
g
i
s
t
r
y
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
s
e
c
t
i
o
n
)
 
i
n
 
p
r
o
c
e
s
s
e
d
.
t
e
r
r
a
i
n
_
t
y
p
e
_
r
e
a
d
_
s
e
c
t
i
o
n
s
(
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
t
e
r
r
a
i
n
)
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
_
m
u
t
(
&
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
.
b
i
n
d
_
s
o
u
n
d
_
r
e
f
e
r
e
n
c
e
s
(
s
e
c
t
i
o
n
,
 
s
o
u
n
d
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
A
r
e
s
 
r
e
f
u
s
a
l
 
c
u
e
s
 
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
 
f
i
x
e
d
 
E
V
A
M
D
 
c
a
t
a
l
o
g
 
t
h
a
t
 
 
 
 
/
/
/
 
o
w
n
s
 
p
r
o
c
e
s
s
 
p
l
a
y
b
a
c
k
.
 
T
h
e
 
r
e
t
a
i
n
e
d
 
I
N
I
 
b
o
d
y
 
s
u
p
p
l
i
e
s
 
e
a
c
h
 
r
e
a
d
 
p
a
s
s
.
 
 
 
 
/
/
/
 
O
n
l
y
 
R
u
l
e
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
 
(
`
a
r
e
s
_
s
w
i
t
c
h
:
:
a
r
e
s
_
w
a
y
`
)
 
h
a
v
e
 
t
h
e
m
.
 
 
 
 
p
u
b
 
f
n
 
b
i
n
d
_
t
y
p
e
_
e
v
a
_
r
e
f
e
r
e
n
c
e
s
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
i
n
i
:
 
&
I
n
i
F
i
l
e
,
 
 
 
 
 
 
 
 
e
v
a
:
 
&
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
s
o
u
n
d
_
i
n
i
:
:
E
v
a
R
e
g
i
s
t
r
y
,
 
 
 
 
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
s
w
 
i
n
 
s
e
l
f
.
s
u
p
e
r
_
w
e
a
p
o
n
s
.
v
a
l
u
e
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
L
o
a
d
F
r
o
m
I
N
I
1
0
0
3
3
3
7
0
 
r
e
a
d
s
 
t
h
e
s
e
 
V
a
l
u
e
a
b
l
e
I
d
x
<
V
o
x
C
l
a
s
s
>
 
i
n
 
t
h
i
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
o
r
d
e
r
 
a
f
t
e
r
 
R
e
a
d
y
/
A
c
t
i
v
a
t
e
d
/
D
e
t
e
c
t
e
d
;
 
n
e
i
t
h
e
r
 
h
a
s
 
a
 
h
a
n
d
l
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
I
n
i
t
i
a
l
i
z
e
 
w
r
i
t
e
.
 
C
t
o
r
1
0
0
3
1
4
6
0
:
 
I
m
p
a
t
i
e
n
t
 
-
1
,
 
S
e
l
e
c
t
T
a
r
g
e
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
n
d
 
I
n
s
u
f
f
i
c
i
e
n
t
F
u
n
d
s
 
F
i
n
d
I
n
d
e
x
 
o
f
 
t
h
e
i
r
 
l
i
t
e
r
a
l
 
n
a
m
e
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
i
m
p
a
t
i
e
n
t
_
e
v
a
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
v
a
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
i
n
i
.
s
e
c
t
i
o
n
(
&
s
w
.
i
d
)
,
 
"
E
V
A
.
I
m
p
a
t
i
e
n
t
"
,
 
"
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
i
n
s
u
f
f
i
c
i
e
n
t
_
f
u
n
d
s
_
e
v
a
 
=
 
e
v
a
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
.
s
e
c
t
i
o
n
(
&
s
w
.
i
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
E
V
A
.
I
n
s
u
f
f
i
c
i
e
n
t
F
u
n
d
s
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
E
V
A
_
I
n
s
u
f
f
i
c
i
e
n
t
F
u
n
d
s
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
.
s
e
l
e
c
t
_
t
a
r
g
e
t
_
e
v
a
 
=
 
e
v
a
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
.
s
e
c
t
i
o
n
(
&
s
w
.
i
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
E
V
A
.
S
e
l
e
c
t
T
a
r
g
e
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
E
V
A
_
S
e
l
e
c
t
T
a
r
g
e
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
o
b
j
e
c
t
 
i
n
 
&
m
u
t
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
y
p
e
E
x
t
 
L
o
a
d
F
r
o
m
I
N
I
1
0
0
3
D
F
B
0
 
r
e
a
d
s
 
b
o
t
h
 
V
a
l
u
e
a
b
l
e
I
d
x
<
V
o
x
C
l
a
s
s
>
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
f
t
e
r
 
t
h
e
 
p
r
o
m
o
t
i
o
n
 
s
o
u
n
d
s
;
 
I
n
i
t
i
a
l
i
z
e
1
0
0
3
D
E
C
0
 
s
e
e
d
s
 
e
a
c
h
 
w
i
t
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
i
n
d
I
n
d
e
x
(
"
E
V
A
_
U
n
i
t
P
r
o
m
o
t
e
d
"
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
c
t
i
o
n
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
&
o
b
j
e
c
t
.
i
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
p
r
o
m
o
t
i
o
n
_
e
v
a
(
[
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
v
a
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
E
V
A
.
V
e
t
e
r
a
n
P
r
o
m
o
t
e
d
"
,
 
"
E
V
A
_
U
n
i
t
P
r
o
m
o
t
e
d
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
v
a
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
s
e
c
t
i
o
n
,
 
"
E
V
A
.
E
l
i
t
e
P
r
o
m
o
t
e
d
"
,
 
"
E
V
A
_
U
n
i
t
P
r
o
m
o
t
e
d
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
]
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
E
V
A
.
L
o
s
t
,
 
r
e
a
d
 
b
e
f
o
r
e
 
t
h
o
s
e
;
 
I
n
i
t
i
a
l
i
z
e
1
0
0
3
D
E
C
0
 
s
e
e
d
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
i
n
d
I
n
d
e
x
(
"
E
V
A
_
U
n
i
t
L
o
s
t
"
)
 
f
o
r
 
e
v
e
r
y
 
t
y
p
e
 
b
u
t
 
a
 
b
u
i
l
d
i
n
g
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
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
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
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
o
b
j
e
c
t
_
t
y
p
e
:
:
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
u
n
i
t
_
l
o
s
t
_
e
v
a
(
e
v
a
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
c
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
E
V
A
.
L
o
s
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
b
u
i
l
d
i
n
g
 
{
 
"
"
 
}
 
e
l
s
e
 
{
 
"
E
V
A
_
U
n
i
t
L
o
s
t
"
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
B
u
i
l
d
i
n
g
T
y
p
e
E
x
t
 
L
o
a
d
F
r
o
m
I
N
I
F
i
l
e
 
1
0
0
0
D
D
4
0
 
r
e
a
d
s
 
L
o
s
t
E
v
a
E
v
e
n
t
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
I
n
i
t
i
a
l
i
z
e
 
o
f
 
1
0
0
0
D
C
F
0
 
s
e
e
d
s
 
F
i
n
d
I
n
d
e
x
(
"
E
V
A
_
T
e
c
h
B
u
i
l
d
i
n
g
L
o
s
t
"
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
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
o
b
j
e
c
t
_
t
y
p
e
:
:
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
b
i
n
d
_
l
o
s
t
_
e
v
a
(
e
v
a
.
r
e
a
d
_
r
u
l
e
s
_
r
e
f
e
r
e
n
c
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
c
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
L
o
s
t
E
v
a
E
v
e
n
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
E
V
A
_
T
e
c
h
B
u
i
l
d
i
n
g
L
o
s
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
P
a
r
s
e
 
a
 
c
o
m
p
l
e
t
e
 
R
u
l
e
S
e
t
 
f
r
o
m
 
a
 
r
u
l
e
s
.
i
n
i
 
I
n
i
F
i
l
e
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
L
o
a
d
s
 
a
l
l
 
t
y
p
e
 
r
e
g
i
s
t
r
i
e
s
,
 
i
n
d
i
v
i
d
u
a
l
 
o
b
j
e
c
t
 
s
e
c
t
i
o
n
s
,
 
a
n
d
 
a
n
y
 
 
 
 
/
/
/
 
w
e
a
p
o
n
s
/
w
a
r
h
e
a
d
s
 
r
e
f
e
r
e
n
c
e
d
 
b
y
 
t
h
o
s
e
 
o
b
j
e
c
t
s
.
 
M
i
s
s
i
n
g
 
s
e
c
t
i
o
n
s
 
 
 
 
/
/
/
 
a
r
e
 
l
o
g
g
e
d
 
a
s
 
w
a
r
n
i
n
g
s
 
b
u
t
 
d
o
n
'
t
 
c
a
u
s
e
 
e
r
r
o
r
s
 
—
 
R
A
2
'
s
 
r
u
l
e
s
.
i
n
i
 
 
 
 
/
/
/
 
s
o
m
e
t
i
m
e
s
 
r
e
f
e
r
e
n
c
e
s
 
s
e
c
t
i
o
n
s
 
t
h
a
t
 
d
o
n
'
t
 
e
x
i
s
t
.
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
i
n
i
(
i
n
i
:
 
&
I
n
i
F
i
l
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
S
e
l
f
,
 
R
u
l
e
s
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
f
r
o
m
_
r
u
l
e
s
_
l
a
y
e
r
s
(
&
R
u
l
e
s
L
a
y
e
r
S
t
a
c
k
:
:
n
e
w
(
i
n
i
.
c
l
o
n
e
(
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
 
r
u
l
e
s
 
a
n
 
e
m
p
t
y
 
`
R
U
L
E
S
M
D
.
I
N
I
`
 
r
e
a
d
s
 
t
o
:
 
e
v
e
r
y
 
k
e
y
 
a
t
 
i
t
s
 
r
e
a
d
e
r
 
 
 
 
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
 
a
n
d
 
n
o
 
t
y
p
e
s
.
 
F
i
x
t
u
r
e
s
 
t
h
a
t
 
e
x
e
r
c
i
s
e
 
n
o
 
r
u
l
e
s
 
d
a
t
a
 
p
a
s
s
 
i
t
 
 
 
 
/
/
/
 
w
h
e
r
e
 
t
h
e
 
g
a
m
e
 
p
a
s
s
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
'
s
 
r
u
l
e
s
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
e
m
p
t
y
_
f
o
r
_
t
e
s
t
(
)
 
-
>
 
&
'
s
t
a
t
i
c
 
R
u
l
e
S
e
t
 
{
 
 
 
 
 
 
 
 
/
/
 
O
n
e
 
f
o
r
 
e
a
c
h
 
R
u
l
e
s
-
r
e
a
d
i
n
g
 
m
o
d
e
 
(
`
a
r
e
s
_
s
w
i
t
c
h
:
:
a
r
e
s
_
w
a
y
`
)
.
 
 
 
 
 
 
 
 
s
t
a
t
i
c
 
E
M
P
T
Y
:
 
[
s
t
d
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
R
u
l
e
S
e
t
>
;
 
2
]
 
=
 
 
 
 
 
 
 
 
 
 
 
 
[
s
t
d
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
,
 
s
t
d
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
]
;
 
 
 
 
 
 
 
 
E
M
P
T
Y
[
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
a
r
e
s
_
s
w
i
t
c
h
:
:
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
)
]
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
 
 
 
 
 
 
 
 
 
 
 
 
R
u
l
e
S
e
t
:
:
f
r
o
m
_
i
n
i
(
&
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
"
"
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
a
n
 
e
m
p
t
y
 
r
u
l
e
s
 
I
N
I
 
r
e
a
d
s
"
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
i
n
i
_
w
i
t
h
_
f
i
x
e
d
_
a
r
t
_
a
n
d
_
s
o
u
n
d
s
_
f
o
r
_
t
e
s
t
(
 
 
 
 
 
 
 
 
i
n
i
:
 
&
I
n
i
F
i
l
e
,
 
 
 
 
 
 
 
 
a
r
t
:
 
&
I
n
i
F
i
l
e
,
 
 
 
 
 
 
 
 
s
o
u
n
d
_
n
a
m
e
s
:
 
&
[
&
s
t
r
]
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
S
e
l
f
,
 
R
u
l
e
s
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
u
t
 
c
a
t
a
l
o
g
 
=
 
S
t
r
i
n
g
:
:
f
r
o
m
(
"
[
S
o
u
n
d
L
i
s
t
]
\
n
"
)
;
 
 
 
 
 
 
 
 
f
o
r
 
(
i
n
d
e
x
,
 
n
a
m
e
)
 
i
n
 
s
o
u
n
d
_
n
a
m
e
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
a
t
a
l
o
g
.
p
u
s
h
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
{
i
n
d
e
x
}
=
{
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
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
o
w
n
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
r
u
l
e
s
:
:
p
r
o
c
e
s
s
_
o
w
n
e
r
:
:
N
a
t
i
v
e
R
u
l
e
s
P
r
o
c
e
s
s
O
w
n
e
r
:
:
f
r
o
m
_
c
o
l
d
_
s
t
a
r
t
_
s
o
u
r
c
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
.
c
l
o
n
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
r
t
.
c
l
o
n
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
d
:
:
s
y
n
c
:
:
A
r
c
:
:
n
e
w
(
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
s
o
u
n
d
_
i
n
i
:
:
S
o
u
n
d
R
e
g
i
s
t
r
y
:
:
f
r
o
m
_
i
n
i
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
d
:
:
s
y
n
c
:
:
A
r
c
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
?
;
 
 
 
 
 
 
 
 
o
w
n
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
l
o
a
d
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
p
r
o
c
e
s
s
_
o
w
n
e
r
:
:
N
a
t
i
v
e
S
c
e
n
a
r
i
o
R
u
l
e
s
P
r
e
f
i
x
:
:
C
a
m
p
a
i
g
n
(
N
o
n
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
I
n
i
F
i
l
e
:
:
e
m
p
t
y
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
l
o
a
d
e
d
|
 
l
o
a
d
e
d
.
i
n
t
o
_
p
a
r
t
s
(
)
.
0
)
 
 
 
 
}
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
i
n
i
_
w
i
t
h
_
f
i
x
e
d
_
a
r
t
_
f
o
r
_
t
e
s
t
(
 
 
 
 
 
 
 
 
i
n
i
:
 
&
I
n
i
F
i
l
e
,
 
 
 
 
 
 
 
 
a
r
t
:
 
&
I
n
i
F
i
l
e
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
S
e
l
f
,
 
R
u
l
e
s
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
f
r
o
m
_
p
r
o
c
e
s
s
e
d
_
r
u
l
e
s
(
&
R
u
l
e
s
L
a
y
e
r
S
t
a
c
k
:
:
n
e
w
(
i
n
i
.
c
l
o
n
e
(
)
)
.
p
r
o
c
e
s
s
_
w
i
t
h
_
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
a
r
t
)
?
)
 
 
 
 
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
r
o
m
_
i
n
i
`
]
 
w
i
t
h
 
t
h
e
 
t
y
p
e
 
s
o
u
n
d
s
 
b
o
u
n
d
,
 
a
s
 
p
r
o
d
u
c
t
i
o
n
 
b
i
n
d
s
 
 
 
 
/
/
/
 
t
h
e
m
,
 
a
g
a
i
n
s
t
 
a
 
S
O
U
N
D
M
D
 
`
[
S
o
u
n
d
L
i
s
t
]
`
 
o
f
 
`
s
o
u
n
d
_
n
a
m
e
s
`
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
i
n
i
_
w
i
t
h
_
s
o
u
n
d
s
_
f
o
r
_
t
e
s
t
(
 
 
 
 
 
 
 
 
i
n
i
:
 
&
I
n
i
F
i
l
e
,
 
 
 
 
 
 
 
 
s
o
u
n
d
_
n
a
m
e
s
:
 
&
[
&
s
t
r
]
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
S
e
l
f
,
 
R
u
l
e
s
E
r
r
o
r
>
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
f
r
o
m
_
i
n
i
_
w
i
t
h
_
f
i
x
e
d
_
a
r
t
_
a
n
d
_
s
o
u
n
d
s
_
f
o
r
_
t
e
s
t
(
i
n
i
,
 
&
I
n
i
F
i
l
e
:
:
e
m
p
t
y
(
)
,
 
s
o
u
n
d
_
n
a
m
e
s
)
 
 
 
 
}
 
 
 
 
f
n
 
f
r
o
m
_
p
r
o
j
e
c
t
e
d
_
i
n
i
(
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
:
 
&
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
s
,
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
:
 
P
r
o
j
e
c
t
e
d
C
o
u
n
t
r
y
S
i
d
e
R
e
g
i
s
t
r
y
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
S
e
l
f
,
 
R
u
l
e
s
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
 
i
n
i
 
=
 
p
r
o
c
e
s
s
e
d
.
i
n
i
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
o
b
j
e
c
t
_
l
i
s
t
:
 
V
e
c
<
O
b
j
e
c
t
T
y
p
e
>
 
=
 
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
o
b
j
e
c
t
_
i
n
d
e
x
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
T
y
p
e
H
a
n
d
l
e
>
 
=
 
L
o
o
k
u
p
M
a
p
:
:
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
:
 
C
a
t
e
g
o
r
y
I
n
d
e
x
<
T
y
p
e
H
a
n
d
l
e
>
 
=
 
C
a
t
e
g
o
r
y
I
n
d
e
x
:
:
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
t
y
p
e
_
a
r
r
a
y
_
i
n
d
i
c
e
s
:
 
C
a
t
e
g
o
r
y
I
n
d
e
x
<
i
3
2
>
 
=
 
C
a
t
e
g
o
r
y
I
n
d
e
x
:
:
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
i
n
f
a
n
t
r
y
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
v
e
h
i
c
l
e
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
a
i
r
c
r
a
f
t
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
b
u
i
l
d
i
n
g
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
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
i
o
n
:
 
P
r
o
d
u
c
t
i
o
n
R
u
l
e
s
 
=
 
P
r
o
d
u
c
t
i
o
n
R
u
l
e
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
g
e
n
e
r
a
l
:
 
G
e
n
e
r
a
l
R
u
l
e
s
 
=
 
G
e
n
e
r
a
l
R
u
l
e
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
(
g
e
n
e
r
a
l
.
d
r
a
i
n
_
m
o
n
e
y
_
f
r
a
m
e
_
d
e
l
a
y
,
 
g
e
n
e
r
a
l
.
d
r
a
i
n
_
m
o
n
e
y
_
a
m
o
u
n
t
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
d
r
a
i
n
_
m
o
n
e
y
_
c
o
n
t
r
o
l
s
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
a
t
t
a
c
k
_
c
u
r
s
o
r
_
o
n
_
d
i
s
g
u
i
s
e
 
=
 
p
r
o
c
e
s
s
e
d
.
a
t
t
a
c
k
_
c
u
r
s
o
r
_
o
n
_
d
i
s
g
u
i
s
e
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
a
l
l
o
w
_
s
h
r
o
u
d
e
d
_
s
u
b
t
e
r
a
n
n
e
a
n
_
m
o
v
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
a
l
l
o
w
_
s
h
r
o
u
d
e
d
_
s
u
b
t
e
r
a
n
n
e
a
n
_
m
o
v
e
s
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
t
r
e
e
_
s
t
r
e
n
g
t
h
 
=
 
p
r
o
c
e
s
s
e
d
.
t
r
e
e
_
s
t
r
e
n
g
t
h
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
t
h
r
e
a
t
_
c
o
e
f
f
i
c
i
e
n
t
_
d
e
f
a
u
l
t
s
 
=
 
p
r
o
c
e
s
s
e
d
.
t
h
r
e
a
t
_
c
o
e
f
f
i
c
i
e
n
t
_
d
e
f
a
u
l
t
s
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
b
o
m
b
_
t
i
c
k
i
n
g
_
s
o
u
n
d
 
=
 
p
r
o
c
e
s
s
e
d
.
b
o
m
b
_
t
i
c
k
i
n
g
_
s
o
u
n
d
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
b
o
m
b
_
a
t
t
a
c
h
_
s
o
u
n
d
 
=
 
p
r
o
c
e
s
s
e
d
.
b
o
m
b
_
a
t
t
a
c
h
_
s
o
u
n
d
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
p
s
y
c
h
i
c
_
r
e
v
e
a
l
_
a
c
t
i
v
a
t
e
_
s
o
u
n
d
 
=
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
p
s
y
c
h
i
c
_
r
e
v
e
a
l
_
a
c
t
i
v
a
t
e
_
s
o
u
n
d
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
l
e
t
 
[
g
u
i
_
b
u
i
l
d
,
 
g
u
i
_
t
a
b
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
s
l
a
m
]
 
=
 
p
r
o
c
e
s
s
e
d
.
u
i
_
s
o
u
n
d
s
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
g
u
i
_
b
u
i
l
d
_
s
o
u
n
d
 
=
 
g
u
i
_
b
u
i
l
d
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
g
u
i
_
t
a
b
_
s
o
u
n
d
 
=
 
g
u
i
_
t
a
b
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
b
u
i
l
d
i
n
g
_
s
l
a
m
 
=
 
b
u
i
l
d
i
n
g
_
s
l
a
m
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
_
,
 
c
o
l
o
r
_
i
n
d
e
x
e
s
)
 
=
 
p
r
o
c
e
s
s
e
d
.
c
o
l
o
r
_
a
d
d
_
s
t
a
t
e
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
l
a
s
e
r
_
t
a
r
g
e
t
_
c
o
l
o
r
 
=
 
c
o
l
o
r
_
i
n
d
e
x
e
s
.
l
a
s
e
r
_
t
a
r
g
e
t
_
c
o
l
o
r
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
i
r
o
n
_
c
u
r
t
a
i
n
_
c
o
l
o
r
 
=
 
c
o
l
o
r
_
i
n
d
e
x
e
s
.
i
r
o
n
_
c
u
r
t
a
i
n
_
c
o
l
o
r
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
b
e
r
s
e
r
k
_
c
o
l
o
r
 
=
 
c
o
l
o
r
_
i
n
d
e
x
e
s
.
b
e
r
s
e
r
k
_
c
o
l
o
r
(
)
;
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
f
o
r
c
e
_
s
h
i
e
l
d
_
c
o
l
o
r
 
=
 
c
o
l
o
r
_
i
n
d
e
x
e
s
.
f
o
r
c
e
_
s
h
i
e
l
d
_
c
o
l
o
r
(
)
;
 
 
 
 
 
 
 
 
/
/
 
`
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
A
I
`
'
s
 
R
e
a
d
I
n
t
 
(
`
0
x
0
0
6
7
3
D
7
E
`
,
 
R
u
l
e
s
+
0
x
1
4
6
0
)
,
 
w
i
t
h
i
n
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
'
s
 
b
o
u
n
d
.
 
 
 
 
 
 
 
 
l
e
t
 
a
i
_
b
a
s
e
_
s
p
a
c
i
n
g
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
_
o
r
_
e
m
p
t
y
(
"
A
I
"
)
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
i
n
t
(
"
A
I
B
a
s
e
S
p
a
c
i
n
g
"
,
 
1
)
 
 
 
 
 
 
 
 
 
 
 
 
.
c
l
a
m
p
(
-
A
I
_
B
A
S
E
_
S
P
A
C
I
N
G
_
L
I
M
I
T
,
 
A
I
_
B
A
S
E
_
S
P
A
C
I
N
G
_
L
I
M
I
T
)
;
 
 
 
 
 
 
 
 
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
-
R
A
2
 
`
[
A
I
]
`
 
o
r
e
-
s
c
a
n
 
r
a
d
i
i
 
(
g
a
m
e
.
e
x
e
 
0
x
0
0
6
4
D
0
0
5
/
0
x
0
0
6
4
D
0
2
5
,
 
 
 
 
 
 
 
 
/
/
 
R
e
a
d
I
n
t
 
i
n
t
o
 
R
u
l
e
s
C
l
a
s
s
+
0
x
1
3
E
0
/
+
0
x
1
3
E
4
;
 
c
o
n
s
t
r
u
c
t
o
r
 
d
e
f
a
u
l
t
 
0
)
.
 
Y
R
 
 
 
 
 
 
 
 
/
/
 
h
a
s
 
n
o
 
s
u
c
h
 
k
e
y
s
,
 
s
o
 
i
t
 
r
e
a
d
s
 
t
h
e
 
0
 
d
e
f
a
u
l
t
 
w
i
t
h
 
n
o
 
b
e
h
a
v
i
o
r
 
c
h
a
n
g
e
.
        let tiberium_near_scan = ini
            .section_or_empty("AI")
            .read_int("TiberiumNearScan", 0);
        let tiberium_far_scan = ini
            .section_or_empty("AI")
            .read_int("TiberiumFarScan", 0);
 
 
 
 
 
 
 
 
/
/
 
`
D
i
f
f
i
c
u
l
t
y
C
l
a
s
s
:
:
R
e
a
d
I
N
I
_
I
n
t
V
e
c
t
o
r
 
@
 
0
x
0
0
4
7
5
D
7
0
`
,
 
r
e
a
c
h
e
d
 
b
y
 
 
 
 
 
 
 
 
/
/
 
`
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
G
e
n
e
r
a
l
`
 
f
o
r
 
A
I
S
l
a
v
e
M
i
n
e
r
N
u
m
b
e
r
 
 
 
 
 
 
 
 
/
/
 
`
0
x
0
0
6
7
0
5
8
5
.
.
0
x
0
0
6
7
0
5
B
7
`
,
 
A
I
E
x
t
r
a
R
e
f
i
n
e
r
i
e
s
 
`
0
x
0
0
6
7
0
5
F
9
.
.
0
x
0
0
6
7
0
6
2
A
`
 
 
 
 
 
 
 
 
/
/
 
a
n
d
 
t
h
e
 
t
h
r
e
e
 
B
a
s
e
D
e
f
e
n
s
e
C
o
u
n
t
s
 
v
e
c
t
o
r
s
 
`
0
x
0
0
6
7
0
0
1
3
.
.
0
x
0
0
6
7
0
0
B
E
`
.
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
s
e
_
d
i
f
f
i
c
u
l
t
y
_
v
e
c
t
o
r
 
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
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
.
s
e
c
t
i
o
n
_
o
r
_
e
m
p
t
y
(
"
G
e
n
e
r
a
l
"
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
i
n
t
_
l
i
s
t
(
k
e
y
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
;
 
 
 
 
 
 
 
 
l
e
t
 
a
i
_
s
l
a
v
e
_
m
i
n
e
r
_
n
u
m
b
e
r
 
=
 
p
a
r
s
e
_
d
i
f
f
i
c
u
l
t
y
_
v
e
c
t
o
r
(
"
A
I
S
l
a
v
e
M
i
n
e
r
N
u
m
b
e
r
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
i
_
e
x
t
r
a
_
r
e
f
i
n
e
r
i
e
s
 
=
 
p
a
r
s
e
_
d
i
f
f
i
c
u
l
t
y
_
v
e
c
t
o
r
(
"
A
I
E
x
t
r
a
R
e
f
i
n
e
r
i
e
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
l
l
i
e
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
 
=
 
p
a
r
s
e
_
d
i
f
f
i
c
u
l
t
y
_
v
e
c
t
o
r
(
"
A
l
l
i
e
d
B
a
s
e
D
e
f
e
n
s
e
C
o
u
n
t
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
o
v
i
e
t
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
 
=
 
p
a
r
s
e
_
d
i
f
f
i
c
u
l
t
y
_
v
e
c
t
o
r
(
"
S
o
v
i
e
t
B
a
s
e
D
e
f
e
n
s
e
C
o
u
n
t
s
"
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
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
 
=
 
p
a
r
s
e
_
d
i
f
f
i
c
u
l
t
y
_
v
e
c
t
o
r
(
"
T
h
i
r
d
B
a
s
e
D
e
f
e
n
s
e
C
o
u
n
t
s
"
)
;
 
 
 
 
 
 
 
 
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
 
R
A
2
 
h
a
r
d
c
o
d
e
s
 
t
h
e
s
e
 
t
h
r
e
e
 
d
i
f
f
i
c
u
l
t
y
 
v
e
c
t
o
r
s
 
i
n
 
g
a
m
e
.
e
x
e
 
a
n
d
 
 
 
 
 
 
 
 
/
/
 
d
o
e
s
 
n
o
t
 
p
r
i
n
t
 
t
h
e
m
 
i
n
t
o
 
r
u
l
e
s
.
i
n
i
 
(
Y
R
 
m
o
v
e
d
 
t
h
e
m
 
t
o
 
r
u
l
e
s
m
d
.
i
n
i
 
w
i
t
h
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
"
f
o
r
m
e
r
l
y
 
h
a
r
d
c
o
d
e
d
"
 
c
o
m
m
e
n
t
)
.
 
W
i
t
h
 
n
o
 
I
N
I
 
v
a
l
u
e
 
V
E
R
A
 
w
o
u
l
d
 
b
u
i
l
d
 
 
 
 
 
 
 
 
/
/
 
e
m
p
t
y
 
v
e
c
t
o
r
s
 
-
>
 
B
a
s
e
P
l
a
n
 
p
r
e
f
l
i
g
h
t
 
f
a
i
l
s
 
-
>
 
M
C
V
 
d
e
p
l
o
y
 
i
s
 
r
e
f
u
s
e
d
 
a
n
d
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
A
I
 
n
e
v
e
r
 
l
e
a
v
e
s
 
i
t
s
 
o
p
e
n
i
n
g
 
l
u
l
l
.
 
O
n
l
y
 
t
h
e
 
R
A
2
 
l
a
u
n
c
h
 
p
r
o
f
i
l
e
 
 
 
 
 
 
 
 
/
/
 
s
u
b
s
t
i
t
u
t
e
s
 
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
a
r
d
c
o
d
e
d
 
v
a
l
u
e
s
;
 
Y
R
 
d
a
t
a
 
a
l
w
a
y
s
 
c
a
r
r
i
e
s
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
k
e
y
s
,
 
s
o
 
t
h
e
 
Y
R
 
p
a
t
h
 
i
s
 
u
n
t
o
u
c
h
e
d
.
 
 
 
 
 
 
 
 
l
e
t
 
(
a
i
_
s
l
a
v
e
_
m
i
n
e
r
_
n
u
m
b
e
r
,
 
a
i
_
e
x
t
r
a
_
r
e
f
i
n
e
r
i
e
s
,
 
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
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
t
i
l
:
:
r
a
2
_
l
a
u
n
c
h
:
:
e
n
a
b
l
e
d
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
a
i
_
s
l
a
v
e
_
m
i
n
e
r
_
n
u
m
b
e
r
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
e
c
!
[
4
,
 
3
,
 
2
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
i
_
s
l
a
v
e
_
m
i
n
e
r
_
n
u
m
b
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
a
i
_
e
x
t
r
a
_
r
e
f
i
n
e
r
i
e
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
e
c
!
[
2
,
 
1
,
 
0
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
i
_
e
x
t
r
a
_
r
e
f
i
n
e
r
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
e
c
!
[
2
5
,
 
2
2
,
 
6
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
i
_
s
l
a
v
e
_
m
i
n
e
r
_
n
u
m
b
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
i
_
e
x
t
r
a
_
r
e
f
i
n
e
r
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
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
 
`
R
u
l
e
s
C
l
a
s
s
:
:
C
o
n
s
t
r
u
c
t
o
r
 
@
 
0
x
0
0
6
6
6
9
2
2
`
 
s
t
o
r
e
s
 
2
0
 
a
t
 
 
 
 
 
 
 
 
/
/
 
+
0
x
E
0
C
;
 
`
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
G
e
n
e
r
a
l
 
@
 
0
x
0
0
6
7
0
1
D
9
.
.
0
x
0
0
6
7
0
1
F
E
`
 
r
e
a
d
s
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
s
i
g
n
e
d
 
`
A
I
N
a
v
a
l
Y
a
r
d
A
d
j
a
c
e
n
c
y
=
`
 
o
v
e
r
r
i
d
e
.
 
 
 
 
 
 
 
 
l
e
t
 
a
i
_
n
a
v
a
l
_
y
a
r
d
_
a
d
j
a
c
e
n
c
y
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
_
o
r
_
e
m
p
t
y
(
"
G
e
n
e
r
a
l
"
)
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
i
n
t
(
"
A
I
N
a
v
a
l
Y
a
r
d
A
d
j
a
c
e
n
c
y
"
,
 
2
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
i
t
i
a
l
_
v
e
t
e
r
a
n
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
_
o
r
_
e
m
p
t
y
(
"
S
p
e
c
i
a
l
F
l
a
g
s
"
)
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
b
o
o
l
(
"
I
n
i
t
i
a
l
V
e
t
e
r
a
n
"
,
 
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
t
e
r
r
a
i
n
_
r
u
l
e
s
:
 
T
e
r
r
a
i
n
R
u
l
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
t
e
r
r
a
i
n
_
r
u
l
e
s
(
)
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
 
t
i
b
e
r
i
u
m
_
t
y
p
e
s
 
=
 
T
i
b
e
r
i
u
m
T
y
p
e
R
e
g
i
s
t
r
y
:
:
f
r
o
m
_
p
r
o
c
e
s
s
e
d
_
r
u
l
e
s
(
p
r
o
c
e
s
s
e
d
)
;
 
 
 
 
 
 
 
 
l
e
t
 
b
r
i
d
g
e
_
r
u
l
e
s
:
 
B
r
i
d
g
e
R
u
l
e
s
 
=
 
B
r
i
d
g
e
R
u
l
e
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
r
a
t
e
_
r
u
l
e
s
 
=
 
C
r
a
t
e
R
u
l
e
s
:
:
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
 
 
 
 
 
 
 
 
/
/
 
O
v
e
r
w
r
i
t
t
e
n
 
f
r
o
m
 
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
e
d
 
l
a
y
e
r
s
 
b
y
 
t
h
e
 
t
w
o
 
c
a
l
l
e
r
s
 
a
b
o
v
e
;
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
p
r
o
j
e
c
t
i
o
n
 
p
a
t
h
 
h
a
s
 
n
o
 
`
[
P
o
w
e
r
u
p
s
]
`
 
a
c
c
u
m
u
l
a
t
o
r
 
o
f
 
i
t
s
 
o
w
n
.
 
 
 
 
 
 
 
 
l
e
t
 
p
o
w
e
r
u
p
s
 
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
p
o
w
e
r
u
p
s
:
:
P
o
w
e
r
u
p
T
a
b
l
e
:
:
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
 
 
 
 
 
 
 
 
l
e
t
 
g
a
r
r
i
s
o
n
_
r
u
l
e
s
:
 
G
a
r
r
i
s
o
n
R
u
l
e
s
 
=
 
G
a
r
r
i
s
o
n
R
u
l
e
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
/
/
 
`
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
W
a
l
l
M
o
d
e
l
`
 
0
x
0
0
6
6
D
1
F
0
 
(
b
o
d
y
 
0
x
0
0
6
6
D
1
F
0
-
0
x
0
0
6
6
D
2
6
2
)
 
 
 
 
 
 
 
 
/
/
 
l
e
a
v
e
s
 
t
h
e
 
c
o
n
s
t
r
u
c
t
o
r
 
v
a
l
u
e
 
(
0
,
 
f
r
o
m
 
0
x
0
0
6
6
7
8
2
5
)
 
i
n
 
p
l
a
c
e
 
w
h
e
n
 
 
 
 
 
 
 
 
/
/
 
`
[
W
a
l
l
M
o
d
e
l
]
`
 
i
s
 
a
b
s
e
n
t
:
 
0
x
0
0
6
6
D
2
0
E
 
p
a
s
s
e
s
 
t
h
e
 
c
u
r
r
e
n
t
 
 
 
 
 
 
 
 
/
/
 
`
[
E
S
I
+
0
x
1
8
5
0
]
`
 
a
s
 
t
h
e
 
d
e
f
a
u
l
t
 
a
n
d
 
0
x
0
0
6
6
D
2
2
E
 
s
t
o
r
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
 
b
a
c
k
.
 
 
 
 
 
 
 
 
l
e
t
 
a
l
l
i
e
d
_
w
a
l
l
_
t
r
a
n
s
p
a
r
e
n
c
y
:
 
b
o
o
l
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
_
o
r
_
e
m
p
t
y
(
"
W
a
l
l
M
o
d
e
l
"
)
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
b
o
o
l
(
"
A
l
l
i
e
d
W
a
l
l
T
r
a
n
s
p
a
r
e
n
c
y
"
,
 
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
l
e
v
a
t
i
o
n
_
m
o
d
e
l
 
=
 
E
l
e
v
a
t
i
o
n
M
o
d
e
l
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
a
d
i
a
t
i
o
n
:
 
R
a
d
i
a
t
i
o
n
R
u
l
e
s
 
=
 
R
a
d
i
a
t
i
o
n
R
u
l
e
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
i
n
s
i
g
n
i
a
_
t
y
p
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
i
n
s
i
g
n
i
a
_
t
y
p
e
s
(
)
.
c
l
o
n
e
d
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
p
h
o
b
o
s
_
d
r
a
w
_
g
l
o
b
a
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
r
u
l
e
s
:
:
i
n
s
i
g
n
i
a
_
t
y
p
e
:
:
P
h
o
b
o
s
D
r
a
w
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
(
s
h
i
e
l
d
_
t
y
p
e
s
,
 
s
h
i
e
l
d
_
g
l
o
b
a
l
s
)
 
=
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
h
i
e
l
d
_
t
y
p
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
s
h
i
e
l
d
_
t
y
p
e
s
(
)
.
c
l
o
n
e
d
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
P
h
o
b
o
s
 
s
h
i
e
l
d
 
t
y
p
e
s
:
 
[
{
}
]
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
h
i
e
l
d
_
t
y
p
e
s
.
n
a
m
e
s
(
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
V
e
c
<
_
>
>
(
)
.
j
o
i
n
(
"
,
 
"
)
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
h
i
e
l
d
_
t
y
p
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
r
u
l
e
s
:
:
p
h
o
b
o
s
_
s
h
i
e
l
d
s
:
:
S
h
i
e
l
d
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
(
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
t
y
p
e
s
,
 
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
g
l
o
b
a
l
s
)
 
=
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
t
y
p
e
s
 
=
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
t
y
p
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
l
o
n
e
d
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
P
h
o
b
o
s
 
d
i
g
i
t
a
l
 
d
i
s
p
l
a
y
 
t
y
p
e
s
:
 
[
{
}
]
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
t
y
p
e
s
.
n
a
m
e
s
(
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
V
e
c
<
_
>
>
(
)
.
j
o
i
n
(
"
,
 
"
)
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
t
y
p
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
r
u
l
e
s
:
:
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
:
:
D
i
g
i
t
a
l
D
i
s
p
l
a
y
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
(
a
t
t
a
c
h
_
e
f
f
e
c
t
_
t
y
p
e
s
,
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
g
l
o
b
a
l
s
)
 
=
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
t
y
p
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
a
t
t
a
c
h
_
e
f
f
e
c
t
_
t
y
p
e
s
(
)
.
c
l
o
n
e
d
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
P
h
o
b
o
s
 
a
t
t
a
c
h
 
e
f
f
e
c
t
 
t
y
p
e
s
:
 
[
{
}
]
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
t
y
p
e
s
.
n
a
m
e
s
(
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
V
e
c
<
_
>
>
(
)
.
j
o
i
n
(
"
,
 
"
)
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
t
y
p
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
r
u
l
e
s
:
:
a
t
t
a
c
h
_
e
f
f
e
c
t
:
:
A
t
t
a
c
h
E
f
f
e
c
t
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
_
g
l
o
b
a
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
r
u
l
e
s
:
:
p
h
o
b
o
s
_
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
:
:
P
l
a
c
e
m
e
n
t
P
r
e
v
i
e
w
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
r
a
d
i
a
t
i
o
n
 
=
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
r
a
d
i
a
t
i
o
n
 
=
 
r
a
d
i
a
t
i
o
n
;
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
i
a
t
i
o
n
.
r
a
d
i
a
t
i
o
n
_
t
y
p
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
r
a
d
i
a
t
i
o
n
_
t
y
p
e
s
(
)
.
c
l
o
n
e
d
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
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
c
a
t
a
l
o
g
 
i
s
 
t
h
e
 
o
n
l
y
 
r
u
l
e
s
 
s
t
a
t
e
 
a
 
m
o
d
 
n
a
m
e
s
 
b
y
 
l
i
s
t
,
 
s
o
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
p
o
r
t
 
i
t
 
o
n
c
e
 
p
e
r
 
l
o
a
d
:
 
a
 
m
i
s
s
i
n
g
 
e
n
t
r
y
 
t
h
e
n
 
s
h
o
w
s
 
u
p
 
h
e
r
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
n
s
t
e
a
d
 
o
f
 
a
s
 
a
n
 
u
n
c
h
a
n
g
e
d
 
r
a
d
i
a
t
i
o
n
 
f
i
e
l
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
P
h
o
b
o
s
 
r
a
d
i
a
t
i
o
n
 
t
y
p
e
s
:
 
[
{
}
]
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
i
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
a
d
i
a
t
i
o
n
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
m
e
s
(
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
V
e
c
<
_
>
>
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
j
o
i
n
(
"
,
 
"
)
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
i
a
t
i
o
n
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
r
a
d
a
r
_
e
v
e
n
t
_
c
o
n
f
i
g
:
 
R
a
d
a
r
E
v
e
n
t
C
o
n
f
i
g
 
=
 
R
a
d
a
r
E
v
e
n
t
C
o
n
f
i
g
:
:
f
r
o
m
_
i
n
i
(
i
n
i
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
r
i
e
s
 
=
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
.
r
u
l
e
s
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
s
i
d
e
_
g
d
i
_
p
o
s
i
t
i
o
n
s
:
 
V
e
c
<
b
o
o
l
>
 
=
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
_
i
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
m
a
p
(
|
(
i
n
d
e
x
,
 
n
a
m
e
)
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
.
s
e
c
t
i
o
n
(
n
a
m
e
)
.
m
a
p
_
o
r
(
i
n
d
e
x
 
=
=
 
0
,
 
|
s
e
c
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
c
t
i
o
n
.
r
e
a
d
_
b
o
o
l
(
"
S
i
d
e
b
a
r
.
G
D
I
P
o
s
i
t
i
o
n
s
"
,
 
i
n
d
e
x
 
=
=
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
s
w
_
s
i
d
e
b
a
r
 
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
p
h
o
b
o
s
_
s
w
_
s
i
d
e
b
a
r
:
:
S
u
p
e
r
W
e
a
p
o
n
S
i
d
e
b
a
r
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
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
l
a
s
h
 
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
p
h
o
b
o
s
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
_
f
l
a
s
h
:
:
S
e
l
e
c
t
i
o
n
F
l
a
s
h
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
f
l
y
_
n
o
_
w
o
b
b
l
e
s
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
u
d
i
o
V
i
s
u
a
l
"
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
s
e
c
t
i
o
n
|
 
s
e
c
t
i
o
n
.
r
e
a
d
_
p
h
o
b
o
s
_
n
u
l
l
a
b
l
e
_
b
o
o
l
(
"
F
l
y
N
o
W
o
b
b
l
e
s
"
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
p
o
w
e
r
_
p
l
a
n
t
_
e
n
h
a
n
c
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
r
u
l
e
s
:
:
p
h
o
b
o
s
_
p
o
w
e
r
_
p
l
a
n
t
_
e
n
h
a
n
c
e
r
:
:
P
o
w
e
r
P
l
a
n
t
E
n
h
a
n
c
e
r
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
p
h
o
b
o
s
_
a
i
r
b
u
r
s
t
 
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
p
h
o
b
o
s
_
a
i
r
b
u
r
s
t
:
:
P
h
o
b
o
s
A
i
r
b
u
r
s
t
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
s
i
d
e
_
s
w
_
s
i
d
e
b
a
r
_
a
r
t
:
 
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
r
u
l
e
s
:
:
p
h
o
b
o
s
_
s
w
_
s
i
d
e
b
a
r
:
:
S
u
p
e
r
W
e
a
p
o
n
S
i
d
e
b
a
r
S
i
d
e
A
r
t
,
 
 
 
 
 
 
 
 
>
 
=
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
_
i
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
m
a
p
(
|
n
a
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
.
s
e
c
t
i
o
n
(
n
a
m
e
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
r
u
l
e
s
:
:
p
h
o
b
o
s
_
s
w
_
s
i
d
e
b
a
r
:
:
S
u
p
e
r
W
e
a
p
o
n
S
i
d
e
b
a
r
S
i
d
e
A
r
t
:
:
f
r
o
m
_
s
e
c
t
i
o
n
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
o
l
o
r
_
s
c
h
e
m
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
r
u
l
e
s
:
:
c
o
l
o
r
_
s
c
h
e
m
e
:
:
p
a
r
s
e
_
c
o
l
o
r
_
s
c
h
e
m
e
s
(
i
n
i
)
;
 
 
 
 
 
 
 
 
/
/
 
P
r
o
d
u
c
t
 
e
x
t
e
n
s
i
o
n
:
 
t
h
e
 
l
o
b
b
y
'
s
 
c
o
l
o
u
r
s
 
b
e
y
o
n
d
 
Y
R
'
s
 
e
i
g
h
t
.
 
T
h
e
 
m
o
d
e
 
 
 
 
 
 
 
 
/
/
 
a
p
p
e
n
d
s
 
t
h
e
 
b
u
i
l
t
-
i
n
 
o
n
e
s
 
`
[
C
o
l
o
r
s
]
`
 
l
e
a
v
e
s
 
o
u
t
,
 
s
o
 
t
h
e
 
r
a
m
p
s
 
b
e
l
o
w
 
 
 
 
 
 
 
 
/
/
 
a
n
d
 
e
v
e
r
y
 
o
t
h
e
r
 
s
c
h
e
m
e
 
c
o
n
s
u
m
e
r
 
h
o
l
d
 
t
h
e
m
.
 
 
 
 
 
 
 
 
l
e
t
 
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
o
l
o
r
_
m
o
d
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
u
l
e
s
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
c
o
l
o
r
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
C
o
l
o
r
M
o
d
e
:
:
f
r
o
m
_
i
n
i
(
i
n
i
,
 
&
m
u
t
 
c
o
l
o
r
_
s
c
h
e
m
e
s
)
;
 
 
 
 
 
 
 
 
l
e
t
 
h
o
u
s
e
_
c
o
l
o
r
_
r
a
m
p
s
 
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
h
o
u
s
e
_
c
o
l
o
r
s
:
:
H
o
u
s
e
C
o
l
o
r
R
a
m
p
s
:
:
f
r
o
m
_
s
c
h
e
m
e
s
(
&
c
o
l
o
r
_
s
c
h
e
m
e
s
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
l
o
r
_
a
d
d
 
=
 
p
r
o
c
e
s
s
e
d
.
c
o
l
o
r
_
a
d
d
_
s
t
a
t
e
(
)
.
0
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
/
/
 
S
t
e
p
 
1
:
 
P
a
r
s
e
 
e
a
c
h
 
t
y
p
e
 
r
e
g
i
s
t
r
y
 
a
n
d
 
l
o
a
d
 
o
b
j
e
c
t
 
s
e
c
t
i
o
n
s
.
 
 
 
 
 
 
 
 
f
o
r
 
&
(
r
e
g
i
s
t
r
y
_
n
a
m
e
,
 
c
a
t
e
g
o
r
y
)
 
i
n
 
T
Y
P
E
_
R
E
G
I
S
T
R
I
E
S
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
p
a
r
s
e
_
r
e
g
i
s
t
r
y
(
i
n
i
,
 
r
e
g
i
s
t
r
y
_
n
a
m
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
R
e
g
i
s
t
r
y
 
[
{
}
]
:
 
{
}
 
e
n
t
r
i
e
s
"
,
 
r
e
g
i
s
t
r
y
_
n
a
m
e
,
 
i
d
s
.
l
e
n
(
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
r
e
g
i
s
t
r
y
_
i
n
d
e
x
,
 
i
d
)
 
i
n
 
i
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
r
r
a
y
_
i
n
d
e
x
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
a
r
r
a
y
_
i
n
d
i
c
e
s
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
s
e
r
t
(
c
a
t
e
g
o
r
y
,
 
i
d
,
 
r
e
g
i
s
t
r
y
_
i
n
d
e
x
 
a
s
 
i
3
2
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
s
e
c
t
i
o
n
)
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
o
b
j
:
 
O
b
j
e
c
t
T
y
p
e
 
=
 
O
b
j
e
c
t
T
y
p
e
:
:
f
r
o
m
_
i
n
i
_
s
e
c
t
i
o
n
(
i
d
,
 
s
e
c
t
i
o
n
,
 
c
a
t
e
g
o
r
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
c
a
t
e
g
o
r
y
 
=
=
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
.
b
a
s
e
_
p
l
a
n
_
t
y
p
e
_
i
n
d
e
x
 
=
 
a
r
r
a
y
_
i
n
d
e
x
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
b
j
.
b
a
s
e
_
r
e
s
e
r
v
a
t
i
o
n
_
w
r
i
t
e
r
_
e
l
i
g
i
b
l
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
.
b
a
s
e
_
r
e
s
e
r
v
a
t
i
o
n
_
s
p
a
c
i
n
g
 
=
 
S
o
m
e
(
a
i
_
b
a
s
e
_
s
p
a
c
i
n
g
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
 
i
s
 
p
e
r
 
n
a
t
i
v
e
 
t
y
p
e
 
r
e
g
i
s
t
r
y
.
 
A
 
d
u
p
l
i
c
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
w
i
t
h
i
n
 
o
n
e
 
r
e
g
i
s
t
r
y
 
r
e
u
s
e
s
 
i
t
s
 
s
l
o
t
;
 
t
h
e
 
s
a
m
e
 
I
D
 
i
n
 
a
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
i
f
f
e
r
e
n
t
 
r
e
g
i
s
t
r
y
 
r
e
m
a
i
n
s
 
a
 
d
i
s
t
i
n
c
t
 
n
a
t
i
v
e
 
t
y
p
e
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
h
a
n
d
l
e
 
=
 
m
a
t
c
h
 
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
T
y
p
e
H
a
n
d
l
e
(
i
d
x
)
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
O
b
j
e
c
t
 
'
{
}
'
 
m
e
r
g
e
s
 
o
n
t
o
 
a
n
 
e
x
i
s
t
i
n
g
 
c
a
s
e
-
d
u
p
l
i
c
a
t
e
 
{
:
?
}
 
t
y
p
e
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
a
t
e
g
o
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
l
i
s
t
[
i
d
x
 
a
s
 
u
s
i
z
e
]
 
=
 
o
b
j
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
T
y
p
e
H
a
n
d
l
e
(
i
d
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
h
a
n
d
l
e
 
=
 
T
y
p
e
H
a
n
d
l
e
(
o
b
j
e
c
t
_
l
i
s
t
.
l
e
n
(
)
 
a
s
 
u
3
2
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
l
i
s
t
.
p
u
s
h
(
o
b
j
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
i
n
s
e
r
t
(
c
a
t
e
g
o
r
y
,
 
i
d
,
 
h
a
n
d
l
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
a
n
d
l
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
b
j
e
c
t
_
i
n
d
e
x
.
g
e
t
(
&
k
e
y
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
p
r
i
o
r
|
 
*
p
r
i
o
r
 
!
=
 
h
a
n
d
l
e
)
 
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
O
b
j
e
c
t
 
'
{
}
'
 
i
s
 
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
 
i
n
 
m
u
l
t
i
p
l
e
 
n
a
t
i
v
e
 
t
y
p
e
 
c
a
t
e
g
o
r
i
e
s
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
P
r
e
s
e
r
v
e
 
t
h
e
 
p
r
e
-
e
x
i
s
t
i
n
g
 
b
r
o
a
d
 
l
o
o
k
u
p
'
s
 
l
a
t
e
r
-
r
e
g
i
s
t
r
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
w
i
n
n
e
r
 
f
o
r
 
c
a
l
l
e
r
s
 
t
h
a
t
 
d
o
 
n
o
t
 
o
w
n
 
a
 
c
a
t
e
g
o
r
y
 
o
r
d
e
r
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
i
n
d
e
x
.
i
n
s
e
r
t
(
k
e
y
,
 
h
a
n
d
l
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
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
t
r
a
c
e
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
O
b
j
e
c
t
 
'
{
}
'
 
l
i
s
t
e
d
 
i
n
 
[
{
}
]
 
b
u
t
 
h
a
s
 
n
o
 
s
e
c
t
i
o
n
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
g
i
s
t
r
y
_
n
a
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
S
t
o
r
e
 
I
D
 
l
i
s
t
s
 
p
e
r
 
c
a
t
e
g
o
r
y
.
 
 
 
 
 
 
 
 
 
 
 
 
m
a
t
c
h
 
c
a
t
e
g
o
r
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
I
n
f
a
n
t
r
y
 
=
>
 
i
n
f
a
n
t
r
y
_
i
d
s
 
=
 
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
V
e
h
i
c
l
e
 
=
>
 
v
e
h
i
c
l
e
_
i
d
s
 
=
 
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
A
i
r
c
r
a
f
t
 
=
>
 
a
i
r
c
r
a
f
t
_
i
d
s
 
=
 
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
=
>
 
b
u
i
l
d
i
n
g
_
i
d
s
 
=
 
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
S
t
e
p
 
2
:
 
W
e
a
p
o
n
T
y
p
e
s
.
 
T
h
e
 
o
r
d
e
r
e
d
 
R
u
l
e
s
 
p
r
o
c
e
s
s
o
r
 
a
l
l
o
c
a
t
e
d
 
e
v
e
r
y
 
 
 
 
 
 
 
 
/
/
 
w
e
a
p
o
n
 
a
 
r
e
a
c
h
e
d
 
r
e
a
d
e
r
 
n
a
m
e
s
 
(
T
e
c
h
n
o
T
y
p
e
 
s
l
o
t
s
,
 
D
e
a
t
h
W
e
a
p
o
n
,
 
 
 
 
 
 
 
 
/
/
 
O
c
c
u
p
y
W
e
a
p
o
n
,
 
S
u
p
e
r
W
e
a
p
o
n
 
W
e
a
p
o
n
T
y
p
e
,
 
[
C
o
m
b
a
t
D
a
m
a
g
e
]
 
D
e
a
t
h
W
e
a
p
o
n
,
 
 
 
 
 
 
 
 
/
/
 
P
r
o
j
e
c
t
i
l
e
 
A
i
r
b
u
r
s
t
W
e
a
p
o
n
/
S
h
r
a
p
n
e
l
W
e
a
p
o
n
,
 
.
.
.
)
 
a
n
d
 
k
e
e
p
s
 
e
a
c
h
 
o
n
e
 
 
 
 
 
 
 
 
/
/
 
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
t
h
i
n
g
 
c
u
r
r
e
n
t
 
r
e
f
e
r
e
n
c
e
s
 
i
t
:
 
A
c
t
i
o
n
4
2
 
i
n
d
e
x
e
s
 
t
h
i
s
 
 
 
 
 
 
 
 
/
/
 
f
a
m
i
l
y
 
d
i
r
e
c
t
l
y
 
(
6
E
2
3
9
0
)
.
 
I
t
s
 
r
e
t
a
i
n
e
d
 
D
a
m
a
g
e
,
 
S
p
e
e
d
,
 
R
a
n
g
e
,
 
 
 
 
 
 
 
 
/
/
 
P
r
o
j
e
c
t
i
l
e
,
 
W
a
r
h
e
a
d
,
 
A
n
i
m
,
 
O
c
c
u
p
a
n
t
A
n
i
m
,
 
O
p
e
n
T
o
p
p
e
d
A
n
i
m
 
a
n
d
 
 
 
 
 
 
 
 
/
/
 
A
t
t
a
c
h
e
d
P
a
r
t
i
c
l
e
S
y
s
t
e
m
 
a
r
e
 
r
e
t
a
i
n
e
d
 
h
e
r
e
;
 
A
s
s
a
u
l
t
A
n
i
m
 
i
s
 
r
e
t
a
i
n
e
d
 
b
y
 
 
 
 
 
 
 
 
/
/
 
t
h
i
s
 
p
a
s
s
 
t
o
o
,
 
a
n
d
 
R
e
p
o
r
t
 
l
i
s
t
s
 
b
i
n
d
 
b
e
l
o
w
 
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
 
S
O
U
N
D
M
D
 
c
a
t
a
l
o
g
.
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
e
a
p
o
n
s
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
W
e
a
p
o
n
H
a
n
d
l
e
>
 
=
 
L
o
o
k
u
p
M
a
p
:
:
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
e
a
p
o
n
_
t
y
p
e
s
:
 
V
e
c
<
W
e
a
p
o
n
T
y
p
e
>
 
=
 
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
 
 
 
 
 
 
 
 
f
o
r
 
s
t
a
t
e
 
i
n
 
p
r
o
c
e
s
s
e
d
.
w
e
a
p
o
n
_
s
t
a
t
e
s
(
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
s
e
c
t
i
o
n
)
 
=
 
i
n
i
.
s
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
.
i
d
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
t
r
a
c
e
!
(
"
W
e
a
p
o
n
 
'
{
}
'
 
a
l
l
o
c
a
t
e
d
 
b
u
t
 
h
a
s
 
n
o
 
s
e
c
t
i
o
n
"
,
 
s
t
a
t
e
.
i
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
e
a
p
o
n
 
=
 
W
e
a
p
o
n
T
y
p
e
:
:
f
r
o
m
_
i
n
i
_
s
e
c
t
i
o
n
(
&
s
e
c
t
i
o
n
.
n
a
m
e
,
 
s
e
c
t
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
s
p
e
e
d
 
=
 
s
t
a
t
e
.
s
p
e
e
d
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
r
a
n
g
e
_
l
e
p
t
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
r
a
n
g
e
_
l
e
p
t
o
n
s
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
p
r
o
j
e
c
t
i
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
r
o
j
e
c
t
i
l
e
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
d
a
m
a
g
e
 
=
 
s
t
a
t
e
.
d
a
m
a
g
e
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
w
a
r
h
e
a
d
 
=
 
s
t
a
t
e
.
w
a
r
h
e
a
d
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
n
i
m
 
=
 
s
t
a
t
e
.
a
n
i
m
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
s
s
a
u
l
t
_
a
n
i
m
 
=
 
s
t
a
t
e
.
a
s
s
a
u
l
t
_
a
n
i
m
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
o
c
c
u
p
a
n
t
_
a
n
i
m
 
=
 
s
t
a
t
e
.
o
c
c
u
p
a
n
t
_
a
n
i
m
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
o
p
e
n
_
t
o
p
p
e
d
_
a
n
i
m
 
=
 
s
t
a
t
e
.
o
p
e
n
_
t
o
p
p
e
d
_
a
n
i
m
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
t
t
a
c
h
e
d
_
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
 
=
 
s
t
a
t
e
.
a
t
t
a
c
h
e
d
_
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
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
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
r
e
s
_
v
i
s
u
a
l
s
.
b
o
l
t
_
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
 
=
 
s
t
a
t
e
.
a
r
e
s
_
b
o
l
t
_
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
r
e
s
_
i
v
a
n
_
b
o
m
b
.
w
a
r
h
e
a
d
 
=
 
s
t
a
t
e
.
a
r
e
s
_
i
v
a
n
_
b
o
m
b
_
w
a
r
h
e
a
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
r
e
s
_
a
b
d
u
c
t
o
r
.
a
n
i
m
 
=
 
s
t
a
t
e
.
a
r
e
s
_
a
b
d
u
c
t
o
r
_
a
n
i
m
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
a
r
e
s
_
c
u
r
s
o
r
s
 
=
 
s
t
a
t
e
.
a
r
e
s
_
c
u
r
s
o
r
s
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
r
e
p
e
a
t
e
d
 
I
D
 
r
e
p
l
a
c
e
s
 
t
h
e
 
e
a
r
l
i
e
r
 
w
e
a
p
o
n
 
u
n
d
e
r
 
i
t
s
 
k
e
y
.
 
T
h
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
s
e
r
v
e
 
i
s
 
`
i
n
s
e
r
t
`
'
s
,
 
s
o
 
t
h
e
 
k
e
y
s
 
i
t
e
r
a
t
e
 
i
n
 
t
h
e
 
o
r
d
e
r
 
t
h
e
y
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
i
d
 
w
h
e
n
 
t
h
e
 
m
a
p
 
h
e
l
d
 
t
h
e
 
w
e
a
p
o
n
s
 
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
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
s
.
r
e
s
e
r
v
e
(
1
)
;
 
 
 
 
 
 
 
 
 
 
 
 
m
a
t
c
h
 
w
e
a
p
o
n
s
.
e
n
t
r
y
(
s
e
c
t
i
o
n
.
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
d
:
:
c
o
l
l
e
c
t
i
o
n
s
:
:
h
a
s
h
_
m
a
p
:
:
E
n
t
r
y
:
:
O
c
c
u
p
i
e
d
(
s
l
o
t
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
_
t
y
p
e
s
[
s
l
o
t
.
g
e
t
(
)
.
0
 
a
s
 
u
s
i
z
e
]
 
=
 
w
e
a
p
o
n
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
d
:
:
c
o
l
l
e
c
t
i
o
n
s
:
:
h
a
s
h
_
m
a
p
:
:
E
n
t
r
y
:
:
V
a
c
a
n
t
(
s
l
o
t
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
l
o
t
.
i
n
s
e
r
t
(
W
e
a
p
o
n
H
a
n
d
l
e
(
w
e
a
p
o
n
_
t
y
p
e
s
.
l
e
n
(
)
 
a
s
 
u
3
2
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
_
t
y
p
e
s
.
p
u
s
h
(
w
e
a
p
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
S
t
e
p
 
3
:
 
P
a
r
s
e
 
w
a
r
h
e
a
d
 
s
e
c
t
i
o
n
s
.
 
T
h
e
 
p
r
o
j
e
c
t
e
d
 
[
W
a
r
h
e
a
d
s
]
 
r
e
g
i
s
t
r
y
 
i
s
 
 
 
 
 
 
 
 
/
/
 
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
o
r
'
s
 
w
h
o
l
e
 
W
a
r
h
e
a
d
 
f
a
m
i
l
y
:
 
t
h
e
 
[
W
a
r
h
e
a
d
s
]
 
v
a
l
u
e
s
 
a
n
d
 
 
 
 
 
 
 
 
/
/
 
e
v
e
r
y
 
r
e
f
e
r
e
n
c
e
-
d
r
i
v
e
n
 
a
l
l
o
c
a
t
i
o
n
,
 
w
e
a
p
o
n
s
'
 
w
a
r
h
e
a
d
s
 
a
n
d
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
[
R
a
d
i
a
t
i
o
n
]
 
R
a
d
S
i
t
e
W
a
r
h
e
a
d
 
i
n
c
l
u
d
e
d
.
        // Assign handles in projected registry order. Iterating a RandomState
        // HashSet here could give two loads of the same rules different handles.
        let warhead_ids = parse_registry(ini, "Warheads");
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
a
r
h
e
a
d
s
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
W
a
r
h
e
a
d
H
a
n
d
l
e
>
 
=
 
L
o
o
k
u
p
M
a
p
:
:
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
a
r
h
e
a
d
_
t
y
p
e
s
:
 
V
e
c
<
W
a
r
h
e
a
d
T
y
p
e
>
 
=
 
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
 
 
 
 
 
 
 
 
f
o
r
 
w
a
r
h
e
a
d
_
i
d
 
i
n
 
&
w
a
r
h
e
a
d
_
i
d
s
 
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
c
t
i
o
n
)
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
w
a
r
h
e
a
d
_
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
 
b
y
 
t
h
e
 
s
e
c
t
i
o
n
'
s
 
c
a
n
o
n
i
c
a
l
 
h
e
a
d
e
r
 
n
a
m
e
,
 
s
o
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
w
o
 
r
e
f
e
r
e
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
g
 
o
n
l
y
 
i
n
 
c
a
s
e
 
r
e
s
o
l
v
e
 
t
o
 
o
n
e
 
t
y
p
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
(
t
h
e
 
o
r
i
g
i
n
a
l
 
e
n
g
i
n
e
 
m
a
t
c
h
e
s
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
l
y
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
a
n
o
n
i
c
a
l
 
=
 
s
e
c
t
i
o
n
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
s
.
e
n
t
r
y
(
c
a
n
o
n
i
c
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
)
.
o
r
_
i
n
s
e
r
t
_
w
i
t
h
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
_
t
y
p
e
s
.
p
u
s
h
(
W
a
r
h
e
a
d
T
y
p
e
:
:
f
r
o
m
_
i
n
i
_
s
e
c
t
i
o
n
(
&
c
a
n
o
n
i
c
a
l
,
 
s
e
c
t
i
o
n
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
W
a
r
h
e
a
d
H
a
n
d
l
e
(
w
a
r
h
e
a
d
_
t
y
p
e
s
.
l
e
n
(
)
 
a
s
 
u
3
2
 
-
 
1
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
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
t
r
a
c
e
!
(
"
W
a
r
h
e
a
d
 
'
{
}
'
 
r
e
f
e
r
e
n
c
e
d
 
b
u
t
 
h
a
s
 
n
o
 
s
e
c
t
i
o
n
"
,
 
w
a
r
h
e
a
d
_
i
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
S
t
e
p
 
4
:
 
C
o
l
l
e
c
t
 
p
r
o
j
e
c
t
i
l
e
 
I
D
s
 
r
e
f
e
r
e
n
c
e
d
 
b
y
 
w
e
a
p
o
n
s
 
a
n
d
 
p
a
r
s
e
 
t
h
e
m
.
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
p
r
o
j
e
c
t
i
l
e
s
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
P
r
o
j
e
c
t
i
l
e
H
a
n
d
l
e
>
 
=
 
L
o
o
k
u
p
M
a
p
:
:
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
:
 
V
e
c
<
P
r
o
j
e
c
t
i
l
e
T
y
p
e
>
 
=
 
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
        // Assign handles in first weapon-reference order. The set only drops
        // repeated references and never determines the iteration order.
        let mut projectile_ids = Vec::new();
        let mut seen_projectile_ids = LookupSet::default();
 
 
 
 
 
 
 
 
f
o
r
 
w
e
a
p
o
n
 
i
n
 
&
w
e
a
p
o
n
_
t
y
p
e
s
 
{
            if let Some(proj_id) = weapon.projectile.as_deref()
                && seen_projectile_ids.insert(proj_id)
            {
                projectile_ids.push(proj_id);
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
        for proj_id in projectile_ids {
 
 
 
 
 
 
 
 
 
 
 
 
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
c
t
i
o
n
)
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
p
r
o
j
_
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
 
b
y
 
c
a
n
o
n
i
c
a
l
 
s
e
c
t
i
o
n
 
n
a
m
e
 
(
s
e
e
 
w
a
r
h
e
a
d
s
 
a
b
o
v
e
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
S
t
o
c
k
 
r
u
l
e
s
m
d
 
r
e
f
e
r
e
n
c
e
s
 
[
I
n
v
i
s
i
b
l
e
L
o
w
]
 
a
s
 
b
o
t
h
 
"
I
n
v
i
s
i
b
l
e
L
o
w
"
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
n
d
 
"
I
n
v
i
s
i
b
l
e
l
o
w
"
;
 
t
h
i
s
 
c
o
l
l
a
p
s
e
s
 
t
h
e
m
 
t
o
 
o
n
e
 
e
n
t
r
y
,
 
a
s
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
o
r
i
g
i
n
a
l
 
e
n
g
i
n
e
 
d
o
e
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
a
n
o
n
i
c
a
l
 
=
 
s
e
c
t
i
o
n
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
i
l
e
s
.
e
n
t
r
y
(
c
a
n
o
n
i
c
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
)
.
o
r
_
i
n
s
e
r
t
_
w
i
t
h
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
u
s
h
(
P
r
o
j
e
c
t
i
l
e
T
y
p
e
:
:
f
r
o
m
_
i
n
i
_
s
e
c
t
i
o
n
(
&
c
a
n
o
n
i
c
a
l
,
 
s
e
c
t
i
o
n
,
 
N
o
n
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
P
r
o
j
e
c
t
i
l
e
H
a
n
d
l
e
(
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
.
l
e
n
(
)
 
a
s
 
u
3
2
 
-
 
1
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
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
t
r
a
c
e
!
(
"
P
r
o
j
e
c
t
i
l
e
 
'
{
}
'
 
r
e
f
e
r
e
n
c
e
d
 
b
u
t
 
h
a
s
 
n
o
 
s
e
c
t
i
o
n
"
,
 
p
r
o
j
_
i
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
S
t
e
p
 
5
:
 
P
a
r
s
e
 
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
 
t
y
p
e
 
r
e
g
i
s
t
r
y
.
 
 
 
 
 
 
 
 
l
e
t
 
a
r
e
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
:
 
B
T
r
e
e
M
a
p
<
_
,
 
_
>
 
=
 
i
f
 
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
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
u
p
e
r
_
w
e
a
p
o
n
_
a
v
a
i
l
a
b
i
l
i
t
y
_
s
t
a
t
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
(
n
a
m
e
,
 
m
e
t
a
d
a
t
a
)
|
 
(
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
,
 
m
e
t
a
d
a
t
a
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
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
B
T
r
e
e
M
a
p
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
 
m
u
t
 
s
u
p
e
r
_
w
e
a
p
o
n
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
>
 
=
 
H
a
s
h
M
a
p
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
 
s
w
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
p
a
r
s
e
_
r
e
g
i
s
t
r
y
(
i
n
i
,
 
"
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
u
p
e
r
_
w
e
a
p
o
n
_
o
r
d
e
r
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
s
w
_
i
d
s
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
f
o
r
 
s
w
_
i
d
 
i
n
 
&
s
w
_
i
d
s
 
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
c
t
i
o
n
)
 
=
 
i
n
i
.
s
e
c
t
i
o
n
(
s
w
_
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
w
 
=
 
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
:
:
f
r
o
m
_
i
n
i
_
s
e
c
t
i
o
n
_
w
i
t
h
_
r
a
n
g
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
_
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
c
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
&
s
w
_
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
e
x
t
|
 
e
x
t
.
l
a
u
n
c
h
(
)
.
r
a
n
g
e
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
.
p
s
y
c
h
i
c
_
r
e
v
e
a
l
_
r
a
d
i
u
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
_
w
e
a
p
o
n
s
.
i
n
s
e
r
t
(
s
w
_
i
d
.
c
l
o
n
e
(
)
,
 
s
w
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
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
t
r
a
c
e
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
S
u
p
e
r
W
e
a
p
o
n
 
'
{
}
'
 
l
i
s
t
e
d
 
i
n
 
[
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
s
]
 
b
u
t
 
h
a
s
 
n
o
 
s
e
c
t
i
o
n
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
w
_
i
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
u
p
e
r
W
e
a
p
o
n
T
y
p
e
s
:
 
{
}
 
l
o
a
d
e
d
"
,
 
s
u
p
e
r
_
w
e
a
p
o
n
s
.
l
e
n
(
)
)
;
 
 
 
 
 
 
 
 
/
/
 
P
a
r
s
e
 
[
C
o
m
b
a
t
D
a
m
a
g
e
]
 
d
e
f
a
u
l
t
s
 
(
p
a
r
t
i
c
l
e
-
s
y
s
t
e
m
 
f
a
l
l
b
a
c
k
s
)
.
 
 
 
 
 
 
 
 
l
e
t
 
c
o
m
b
a
t
_
d
a
m
a
g
e
:
 
C
o
m
b
a
t
D
a
m
a
g
e
D
e
f
a
u
l
t
s
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
C
o
m
b
a
t
D
a
m
a
g
e
"
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
C
o
m
b
a
t
D
a
m
a
g
e
D
e
f
a
u
l
t
s
:
:
f
r
o
m
_
i
n
i
_
s
e
c
t
i
o
n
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
 
 
 
 
 
 
 
 
/
/
 
[
C
o
m
b
a
t
D
a
m
a
g
e
]
 
I
o
n
C
a
n
n
o
n
W
a
r
h
e
a
d
,
 
C
4
W
a
r
h
e
a
d
 
a
n
d
 
C
r
u
s
h
W
a
r
h
e
a
d
:
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
o
r
d
e
r
e
d
 
P
r
o
c
e
s
s
 
o
w
n
e
r
'
s
,
 
p
u
b
l
i
s
h
e
d
 
b
y
 
f
r
o
m
_
p
r
o
c
e
s
s
e
d
_
r
u
l
e
s
.
 
 
 
 
 
 
 
 
l
e
t
 
b
r
i
d
g
e
_
w
a
r
h
e
a
d
s
 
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
b
r
i
d
g
e
_
w
a
r
h
e
a
d
s
:
:
B
r
i
d
g
e
W
a
r
h
e
a
d
s
:
:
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
m
i
n
d
_
c
o
n
t
r
o
l
 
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
m
i
n
d
_
c
o
n
t
r
o
l
_
r
u
l
e
s
:
:
M
i
n
d
C
o
n
t
r
o
l
R
u
l
e
s
:
:
f
r
o
m
_
i
n
i
(
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
,
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
c
e
s
s
e
d
.
m
i
n
d
_
c
o
n
t
r
o
l
_
a
t
t
a
c
k
_
l
i
n
e
_
f
r
a
m
e
s
(
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
[
c
a
p
t
u
r
e
,
 
r
e
l
e
a
s
e
,
 
o
v
e
r
l
o
a
d
]
 
=
 
p
r
o
c
e
s
s
e
d
.
m
i
n
d
_
c
o
n
t
r
o
l
_
s
o
u
n
d
s
(
)
;
 
 
 
 
 
 
 
 
m
i
n
d
_
c
o
n
t
r
o
l
.
m
i
n
d
_
c
o
n
t
r
o
l
_
s
o
u
n
d
 
=
 
c
a
p
t
u
r
e
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
m
i
n
d
_
c
o
n
t
r
o
l
.
m
i
n
d
_
c
l
e
a
r
e
d
_
s
o
u
n
d
 
=
 
r
e
l
e
a
s
e
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
m
i
n
d
_
c
o
n
t
r
o
l
.
o
v
e
r
l
o
a
d
_
s
o
u
n
d
 
=
 
o
v
e
r
l
o
a
d
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
 
 
 
 
/
/
 
[
G
e
n
e
r
a
l
]
 
r
o
c
k
e
t
 
b
l
o
c
k
s
 
+
 
[
C
o
m
b
a
t
D
a
m
a
g
e
]
 
m
i
s
s
i
l
e
 
w
a
r
h
e
a
d
s
,
 
r
e
t
a
i
n
e
d
 
 
 
 
 
 
 
 
/
/
 
p
a
s
s
 
b
y
 
p
a
s
s
 
b
y
 
t
h
e
 
o
r
d
e
r
e
d
 
P
r
o
c
e
s
s
 
o
w
n
e
r
.
 
 
 
 
 
 
 
 
l
e
t
 
m
i
s
s
i
l
e
_
s
p
a
w
n
 
=
 
p
r
o
c
e
s
s
e
d
.
m
i
s
s
i
l
e
_
s
p
a
w
n
(
)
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
4
_
d
e
l
a
y
 
=
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
_
o
r
_
e
m
p
t
y
(
"
C
o
m
b
a
t
D
a
m
a
g
e
"
)
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
d
o
u
b
l
e
(
"
C
4
D
e
l
a
y
"
,
 
0
.
0
3
)
;
 
 
 
 
 
 
 
 
/
/
 
P
e
r
-
m
i
s
s
i
o
n
 
b
e
h
a
v
i
o
u
r
 
t
a
b
l
e
 
f
r
o
m
 
t
h
e
 
[
<
M
i
s
s
i
o
n
N
a
m
e
>
]
 
s
e
c
t
i
o
n
s
.
 
 
 
 
 
 
 
 
l
e
t
 
m
i
s
s
i
o
n
_
c
o
n
t
r
o
l
 
=
 
M
i
s
s
i
o
n
C
o
n
t
r
o
l
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
;
 
 
 
 
 
 
 
 
/
/
 
P
a
r
s
e
 
[
T
e
r
r
a
i
n
T
y
p
e
s
]
 
r
e
g
i
s
t
r
y
 
→
 
p
e
r
-
t
y
p
e
 
s
e
c
t
i
o
n
s
 
(
T
I
B
T
R
E
0
1
,
 
T
R
E
E
0
1
,
 
e
t
c
.
)
.
 
 
 
 
 
 
 
 
l
e
t
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
T
e
r
r
a
i
n
O
b
j
e
c
t
T
y
p
e
>
 
=
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
.
t
e
r
r
a
i
n
_
t
y
p
e
_
p
r
o
j
e
c
t
i
o
n
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
t
e
r
r
a
i
n
|
 
(
t
e
r
r
a
i
n
.
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
,
 
t
e
r
r
a
i
n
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
T
e
r
r
a
i
n
T
y
p
e
s
:
 
{
}
 
l
o
a
d
e
d
 
(
{
}
 
w
i
t
h
 
S
p
a
w
n
s
T
i
b
e
r
i
u
m
=
y
e
s
)
"
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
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
t
|
 
t
.
s
p
a
w
n
s
_
t
i
b
e
r
i
u
m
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
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
/
/
 
P
r
e
s
e
r
v
e
 
a
c
t
u
a
l
 
a
l
l
o
c
a
t
i
o
n
s
 
a
n
d
 
p
e
r
-
p
a
s
s
 
b
i
n
d
i
n
g
s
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
 
 
 
 
 
 
 
 
/
/
 
c
o
n
s
t
r
u
c
t
o
r
-
o
n
l
y
 
p
a
r
t
i
c
l
e
s
 
r
e
a
c
h
e
d
 
t
h
r
o
u
g
h
 
H
o
l
d
s
W
h
a
t
/
N
e
x
t
P
a
r
t
i
c
l
e
.
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
t
i
c
l
e
_
t
y
p
e
s
 
=
 
p
r
o
c
e
s
s
e
d
.
p
a
r
t
i
c
l
e
_
t
y
p
e
_
p
r
o
j
e
c
t
i
o
n
s
(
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
V
e
c
<
_
>
>
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
,
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
_
b
y
_
n
a
m
e
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
s
e
_
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
(
p
r
o
c
e
s
s
e
d
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
,
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
_
b
y
_
n
a
m
e
)
 
=
 
p
a
r
s
e
_
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
(
p
r
o
c
e
s
s
e
d
)
;
 
 
 
 
 
 
 
 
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
R
u
l
e
S
e
t
 
l
o
a
d
e
d
:
 
{
}
 
o
b
j
e
c
t
s
 
(
{
}
 
i
n
f
,
 
{
}
 
v
e
h
,
 
{
}
 
a
i
r
,
 
{
}
 
b
l
d
)
,
 
\
 
 
 
 
 
 
 
 
 
 
 
 
 
{
}
 
w
e
a
p
o
n
s
,
 
{
}
 
w
a
r
h
e
a
d
s
,
 
{
}
 
p
r
o
j
e
c
t
i
l
e
s
,
 
\
 
 
 
 
 
 
 
 
 
 
 
 
 
{
}
 
p
a
r
t
i
c
l
e
 
t
y
p
e
s
,
 
{
}
 
p
a
r
t
i
c
l
e
 
s
y
s
t
e
m
 
t
y
p
e
s
"
,
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
l
i
s
t
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
f
a
n
t
r
y
_
i
d
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
v
e
h
i
c
l
e
_
i
d
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
r
c
r
a
f
t
_
i
d
s
.
l
e
n
(
)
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
i
d
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
i
l
e
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
t
i
c
l
e
_
t
y
p
e
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
.
l
e
n
(
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
/
/
 
L
o
c
k
s
t
e
p
 
i
n
v
a
r
i
a
n
t
:
 
`
l
o
o
k
u
p
_
c
i
`
'
s
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
s
c
a
n
 
i
s
 
d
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
 
 
 
 
 
 
 
 
/
/
 
o
n
l
y
 
i
f
 
n
o
 
t
w
o
 
s
t
o
r
e
d
 
t
y
p
e
 
n
a
m
e
s
 
a
r
e
 
e
q
u
a
l
 
i
g
n
o
r
i
n
g
 
c
a
s
e
.
 
T
h
e
 
o
r
i
g
i
n
a
l
 
 
 
 
 
 
 
 
/
/
 
e
n
g
i
n
e
'
s
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
f
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
 
m
e
r
g
e
s
 
c
a
s
e
-
d
u
p
l
i
c
a
t
e
 
n
a
m
e
s
,
 
 
 
 
 
 
 
 
/
/
 
g
u
a
r
a
n
t
e
e
i
n
g
 
t
h
i
s
 
f
o
r
 
v
a
l
i
d
 
d
a
t
a
;
 
a
s
s
e
r
t
 
i
t
 
i
n
 
d
e
b
u
g
 
s
o
 
a
 
m
a
l
f
o
r
m
e
d
 
I
N
I
 
 
 
 
 
 
 
 
/
/
 
s
u
r
f
a
c
e
s
 
l
o
u
d
l
y
 
i
n
s
t
e
a
d
 
o
f
 
d
e
s
y
n
c
i
n
g
 
s
i
l
e
n
t
l
y
 
i
n
 
l
o
c
k
s
t
e
p
.
 
C
o
m
p
i
l
e
d
 
o
u
t
 
 
 
 
 
 
 
 
/
/
 
o
f
 
r
e
l
e
a
s
e
,
 
s
o
 
n
o
r
m
a
l
 
p
l
a
y
 
p
a
y
s
 
n
o
t
h
i
n
g
.
 
 
 
 
 
 
 
 
#
[
c
f
g
(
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
i
o
n
s
)
]
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
h
e
c
k
_
u
n
i
q
u
e
_
c
i
 
=
 
|
l
a
b
e
l
:
 
&
s
t
r
,
 
k
e
y
s
:
 
V
e
c
<
&
S
t
r
i
n
g
>
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
l
o
w
e
r
e
d
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
k
e
y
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
k
|
 
k
.
t
o
_
a
s
c
i
i
_
l
o
w
e
r
c
a
s
e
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
w
e
r
e
d
.
s
o
r
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
p
a
i
r
 
i
n
 
l
o
w
e
r
e
d
.
w
i
n
d
o
w
s
(
2
)
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
i
r
[
0
]
,
 
p
a
i
r
[
1
]
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
{
l
a
b
e
l
}
:
 
t
y
p
e
 
n
a
m
e
s
 
c
o
l
l
i
d
e
 
i
g
n
o
r
i
n
g
 
c
a
s
e
 
(
{
:
?
}
)
 
—
 
b
r
e
a
k
s
 
d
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
 
l
o
o
k
u
p
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
i
r
[
0
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
O
b
j
e
c
t
s
 
m
e
r
g
e
 
c
a
s
e
-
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
t
 
i
n
s
e
r
t
 
(
f
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
)
,
 
s
o
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
u
p
p
e
r
c
a
s
e
-
k
e
y
e
d
 
i
n
d
e
x
 
c
a
n
'
t
 
h
o
l
d
 
a
 
c
a
s
e
-
c
o
l
l
i
s
i
o
n
 
b
y
 
c
o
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
.
 
 
 
 
 
 
 
 
 
 
 
 
c
h
e
c
k
_
u
n
i
q
u
e
_
c
i
(
"
w
e
a
p
o
n
s
"
,
 
w
e
a
p
o
n
s
.
k
e
y
s
(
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
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
h
e
c
k
_
u
n
i
q
u
e
_
c
i
(
"
w
a
r
h
e
a
d
s
"
,
 
w
a
r
h
e
a
d
s
.
k
e
y
s
(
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
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
h
e
c
k
_
u
n
i
q
u
e
_
c
i
(
"
p
r
o
j
e
c
t
i
l
e
s
"
,
 
p
r
o
j
e
c
t
i
l
e
s
.
k
e
y
s
(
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
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
h
e
c
k
_
u
n
i
q
u
e
_
c
i
(
"
s
u
p
e
r
_
w
e
a
p
o
n
s
"
,
 
s
u
p
e
r
_
w
e
a
p
o
n
s
.
k
e
y
s
(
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
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
P
r
o
d
u
c
t
 
e
x
t
e
n
s
i
o
n
:
 
c
o
m
m
a
n
d
e
r
 
p
e
r
s
o
n
a
l
i
t
i
e
s
 
(
[
A
I
P
e
r
s
o
n
a
l
i
t
i
e
s
]
)
.
 
T
h
e
 
 
 
 
 
 
 
 
/
/
 
r
e
g
i
s
t
r
y
 
w
a
l
k
 
s
t
a
y
s
 
h
e
r
e
 
s
o
 
t
h
e
 
s
t
o
r
e
d
-
I
D
 
p
r
o
j
e
c
t
i
o
n
 
h
a
s
 
o
n
e
 
o
w
n
e
r
;
 
 
 
 
 
 
 
 
/
/
 
w
i
t
h
o
u
t
 
t
h
e
 
s
e
c
t
i
o
n
 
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
 
i
s
 
e
m
p
t
y
 
a
n
d
 
n
o
t
h
i
n
g
 
e
l
s
e
 
c
h
a
n
g
e
s
.
 
 
 
 
 
 
 
 
/
/
 
 
 
 
 
 
 
 
/
/
 
`
C
o
u
n
t
r
y
=
`
 
i
s
 
t
h
e
 
o
n
l
y
 
f
i
l
t
e
r
 
a
 
p
e
r
s
o
n
a
l
i
t
y
 
i
s
 
w
r
i
t
t
e
n
 
w
i
t
h
,
 
a
t
 
 
 
 
 
 
 
 
/
/
 
`
r
u
l
e
s
.
i
n
i
`
'
s
 
`
O
w
n
e
r
=
`
 
g
r
a
n
u
l
a
r
i
t
y
:
 
e
x
a
c
t
 
`
[
C
o
u
n
t
r
i
e
s
]
`
 
k
e
y
s
,
 
m
a
t
c
h
e
d
 
 
 
 
 
 
 
 
/
/
 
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
 
h
o
u
s
e
'
s
 
o
w
n
 
c
o
u
n
t
r
y
 
n
a
m
e
.
 
N
o
t
h
i
n
g
 
h
e
r
e
 
n
e
e
d
s
 
t
h
e
 
c
o
u
n
t
r
y
 
 
 
 
 
 
 
 
/
/
 
o
r
 
s
i
d
e
 
t
a
b
l
e
s
,
 
w
h
i
c
h
 
i
s
 
w
h
a
t
 
l
e
t
s
 
a
 
m
o
d
'
s
 
o
w
n
 
c
o
u
n
t
r
y
 
t
a
k
e
 
p
a
r
t
 
 
 
 
 
 
 
 
/
/
 
w
i
t
h
o
u
t
 
r
e
g
i
s
t
e
r
i
n
g
 
a
n
y
t
h
i
n
g
.
 
 
 
 
 
 
 
 
l
e
t
 
p
e
r
s
o
n
a
l
i
t
i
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
r
u
l
e
s
:
:
p
e
r
s
o
n
a
l
i
t
y
:
:
p
a
r
s
e
_
p
e
r
s
o
n
a
l
i
t
i
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
,
 
 
 
 
 
 
 
 
 
 
 
 
&
p
a
r
s
e
_
r
e
g
i
s
t
r
y
(
i
n
i
,
 
"
A
I
P
e
r
s
o
n
a
l
i
t
i
e
s
"
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
r
u
l
e
s
 
=
 
R
u
l
e
S
e
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
l
i
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
i
n
d
e
x
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
r
i
a
l
:
 
n
e
x
t
_
r
u
l
e
_
s
e
t
_
s
e
r
i
a
l
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
_
n
a
m
e
s
:
 
D
e
f
a
u
l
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
,
 
 
 
 
 
 
 
 
 
 
 
 
n
a
t
i
v
e
_
t
e
c
h
n
o
_
t
y
p
e
_
o
r
d
e
r
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
t
e
c
h
n
o
_
t
y
p
e
_
f
i
r
s
t
:
 
L
o
o
k
u
p
M
a
p
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
a
r
r
a
y
_
i
n
d
i
c
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
s
,
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
_
a
r
r
a
y
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
i
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
r
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
i
d
s
:
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
.
c
o
u
n
t
r
y
_
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
:
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
.
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
_
i
d
s
:
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
.
s
i
d
e
_
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
p
e
r
s
o
n
a
l
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
m
a
n
d
e
r
_
f
e
e
d
b
a
c
k
:
 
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
p
e
r
s
o
n
a
l
i
t
y
:
:
p
a
r
s
e
_
c
o
m
m
a
n
d
e
r
_
f
e
e
d
b
a
c
k
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
e
n
d
_
g
a
m
e
_
s
c
r
e
e
n
s
:
 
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
e
n
d
_
g
a
m
e
:
:
p
a
r
s
e
_
e
n
d
_
g
a
m
e
_
s
c
r
e
e
n
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
p
a
r
s
e
_
r
e
g
i
s
t
r
y
(
i
n
i
,
 
"
E
n
d
G
a
m
e
S
c
r
e
e
n
s
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
_
g
d
i
_
p
o
s
i
t
i
o
n
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
s
w
_
s
i
d
e
b
a
r
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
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
l
a
s
h
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
f
l
y
_
n
o
_
w
o
b
b
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
p
o
w
e
r
_
p
l
a
n
t
_
e
n
h
a
n
c
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
p
h
o
b
o
s
_
a
i
r
b
u
r
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
_
s
w
_
s
i
d
e
b
a
r
_
a
r
t
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
_
e
x
t
e
n
s
i
o
n
s
:
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
.
s
i
d
e
_
e
x
t
e
n
s
i
o
n
s
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
_
i
n
d
i
c
e
s
:
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
.
s
i
d
e
_
i
n
d
i
c
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
s
i
d
e
s
:
 
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
.
c
o
u
n
t
r
y
_
s
i
d
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
l
o
r
_
s
c
h
e
m
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
_
c
o
l
o
r
_
r
a
m
p
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
l
o
r
_
a
d
d
,
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
d
u
c
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
g
e
n
e
r
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
v
e
a
l
_
t
r
i
g
g
e
r
_
r
a
d
i
u
s
:
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
_
o
r
_
e
m
p
t
y
(
"
G
e
n
e
r
a
l
"
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
i
n
t
(
"
R
e
v
e
a
l
T
r
i
g
g
e
r
R
a
d
i
u
s
"
,
 
5
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
_
b
a
s
e
_
s
p
a
c
i
n
g
,
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
o
r
d
e
r
e
d
 
R
u
l
e
s
 
p
r
o
c
e
s
s
o
r
 
p
u
b
l
i
s
h
e
s
 
t
h
e
s
e
 
l
i
s
t
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
(
`
r
u
l
e
s
_
t
y
p
e
_
r
e
f
e
r
e
n
c
e
s
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
s
h
i
p
y
a
r
d
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
p
a
i
r
_
b
a
y
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
c
o
n
s
t
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
p
o
w
e
r
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
r
e
f
i
n
e
r
y
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
b
a
r
r
a
c
k
s
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
t
e
c
h
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
w
e
a
p
o
n
s
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
r
a
d
a
r
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
e
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
s
o
v
i
e
t
_
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
c
r
e
t
e
_
w
a
l
l
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
n
s
_
g
a
t
e
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
e
w
_
g
a
t
e
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
r
v
e
s
t
e
r
_
u
n
i
t
_
t
y
p
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
_
s
l
a
v
e
_
m
i
n
e
r
_
n
u
m
b
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
_
e
x
t
r
a
_
r
e
f
i
n
e
r
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
e
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
s
o
v
i
e
t
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
b
e
r
i
u
m
_
n
e
a
r
_
s
c
a
n
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
b
e
r
i
u
m
_
f
a
r
_
s
c
a
n
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
_
n
a
v
a
l
_
y
a
r
d
_
a
d
j
a
c
e
n
c
y
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
t
i
a
l
_
v
e
t
e
r
a
n
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
f
a
n
t
r
y
_
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
v
e
h
i
c
l
e
_
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
r
c
r
a
f
t
_
i
d
s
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
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
p
r
e
r
e
q
u
i
s
i
t
e
_
l
i
s
t
s
:
 
D
e
f
a
u
l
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
s
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
a
r
m
o
r
s
:
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
a
r
m
o
r
s
(
)
.
c
l
o
n
e
d
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
e
m
p
_
s
p
a
r
k
l
e
s
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
D
e
c
i
d
e
d
 
b
y
 
`
f
r
o
m
_
p
r
o
c
e
s
s
e
d
_
r
u
l
e
s
`
 
o
n
c
e
 
i
t
s
 
r
e
a
d
e
r
s
 
r
a
n
.
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
k
e
p
t
_
o
f
f
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
p
h
o
b
o
s
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
a
2
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
g
l
o
b
a
l
_
c
o
n
t
r
o
l
s
:
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
g
l
o
b
a
l
_
c
o
n
t
r
o
l
s
(
)
.
c
l
o
n
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
m
o
u
s
e
_
c
u
r
s
o
r
s
:
 
p
r
o
c
e
s
s
e
d
.
a
r
e
s
_
m
o
u
s
e
_
c
u
r
s
o
r
s
(
)
.
c
l
o
n
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
c
u
r
s
o
r
s
:
 
p
r
o
c
e
s
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
r
e
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
c
u
r
s
o
r
_
s
t
a
t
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
(
n
a
m
e
,
 
c
u
r
s
o
r
s
)
|
 
(
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
,
 
c
u
r
s
o
r
s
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
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
p
h
o
b
o
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
:
 
B
T
r
e
e
M
a
p
:
:
n
e
w
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
:
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
_
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
:
:
P
a
r
a
l
l
e
l
A
i
Q
u
e
u
e
R
u
l
e
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
_
a
l
t
e
r
n
a
t
e
s
:
 
H
a
s
h
S
e
t
:
:
n
e
w
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
b
e
r
i
u
m
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
_
r
e
g
i
s
t
r
y
:
 
s
t
d
:
:
s
y
n
c
:
:
A
r
c
:
:
n
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
o
v
e
r
l
a
y
_
t
y
p
e
s
:
:
O
v
e
r
l
a
y
T
y
p
e
R
e
g
i
s
t
r
y
:
:
f
r
o
m
_
p
r
o
c
e
s
s
e
d
_
r
u
l
e
s
(
p
r
o
c
e
s
s
e
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
_
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
p
o
w
e
r
u
p
s
,
 
 
 
 
 
 
 
 
 
 
 
 
g
a
r
r
i
s
o
n
_
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
e
d
_
w
a
l
l
_
t
r
a
n
s
p
a
r
e
n
c
y
,
 
 
 
 
 
 
 
 
 
 
 
 
e
l
e
v
a
t
i
o
n
_
m
o
d
e
l
,
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
i
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
i
a
t
i
o
n
_
s
i
t
e
_
w
a
r
h
e
a
d
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
s
h
i
e
l
d
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
i
n
s
i
g
n
i
a
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
p
h
o
b
o
s
_
d
r
a
w
_
g
l
o
b
a
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
s
h
i
e
l
d
_
g
l
o
b
a
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
c
r
i
t
_
g
l
o
b
a
l
s
:
 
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
p
h
o
b
o
s
_
c
r
i
t
:
:
C
r
i
t
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
i
n
v
u
l
n
e
r
a
b
i
l
i
t
y
_
g
l
o
b
a
l
s
:
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
v
u
l
n
e
r
a
b
i
l
i
t
y
_
r
u
l
e
s
:
:
I
n
v
u
l
n
e
r
a
b
i
l
i
t
y
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
p
h
o
b
o
s
_
w
a
r
h
e
a
d
_
a
n
i
m
:
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
_
w
a
r
h
e
a
d
_
a
n
i
m
:
:
P
h
o
b
o
s
W
a
r
h
e
a
d
A
n
i
m
G
l
o
b
a
l
s
:
:
f
r
o
m
_
i
n
i
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
g
l
o
b
a
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
g
l
o
b
a
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
_
g
l
o
b
a
l
s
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
o
l
o
r
_
m
o
d
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
e
v
e
n
t
_
c
o
n
f
i
g
,
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
_
w
e
a
p
o
n
s
,
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
_
w
e
a
p
o
n
_
o
r
d
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
b
a
t
_
d
a
m
a
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
w
a
r
h
e
a
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
m
i
n
d
_
c
o
n
t
r
o
l
,
 
 
 
 
 
 
 
 
 
 
 
 
m
i
s
s
i
l
e
_
s
p
a
w
n
,
 
 
 
 
 
 
 
 
 
 
 
 
c
4
_
d
e
l
a
y
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
t
i
c
l
e
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
_
b
y
_
n
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
_
b
y
_
n
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
m
u
d
g
e
_
t
y
p
e
s
:
 
S
m
u
d
g
e
T
y
p
e
R
e
g
i
s
t
r
y
:
:
f
r
o
m
_
r
u
l
e
s
_
i
n
i
(
i
n
i
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
t
_
r
e
g
i
s
t
r
y
:
 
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
a
r
t
_
d
a
t
a
:
:
A
r
t
R
e
g
i
s
t
r
y
:
:
e
m
p
t
y
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
n
i
m
_
t
y
p
e
_
a
r
t
_
r
e
a
d
_
s
t
a
t
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
a
n
i
m
_
t
y
p
e
_
i
m
a
g
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
a
n
i
m
_
t
y
p
e
_
r
e
f
e
r
e
n
c
e
s
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
a
n
i
m
_
t
y
p
e
_
n
a
m
e
s
:
 
i
n
i
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
c
t
i
o
n
(
"
A
n
i
m
a
t
i
o
n
s
"
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
l
a
t
_
m
a
p
(
|
s
e
c
t
i
o
n
|
 
s
e
c
t
i
o
n
.
r
e
g
i
s
t
r
y
_
i
d
s
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
n
a
m
e
|
 
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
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
n
a
m
e
|
 
!
n
a
m
e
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
c
o
l
l
e
c
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
e
f
f
e
c
t
_
a
s
s
e
t
s
:
 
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
e
f
f
e
c
t
_
a
s
s
e
t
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
E
f
f
e
c
t
A
s
s
e
t
C
a
t
a
l
o
g
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
v
o
x
e
l
_
a
s
s
e
t
s
:
 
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
v
o
x
e
l
_
a
s
s
e
t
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
V
o
x
e
l
A
s
s
e
t
C
a
t
a
l
o
g
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
v
o
x
e
l
_
m
o
d
e
l
_
p
l
a
n
:
 
p
r
o
c
e
s
s
e
d
.
v
o
x
e
l
_
m
o
d
e
l
_
p
l
a
n
(
)
.
c
l
o
n
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
u
p
_
a
s
s
e
t
s
:
 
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
b
u
i
l
d
u
p
_
a
s
s
e
t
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
B
u
i
l
d
u
p
A
s
s
e
t
C
a
t
a
l
o
g
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
b
b
l
e
_
a
s
s
e
t
s
:
 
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
b
u
i
l
d
i
n
g
_
r
u
b
b
l
e
:
:
R
u
b
b
l
e
A
s
s
e
t
C
a
t
a
l
o
g
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
a
s
s
e
t
s
:
 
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
t
e
r
r
a
i
n
_
a
s
s
e
t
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
T
e
r
r
a
i
n
A
s
s
e
t
C
a
t
a
l
o
g
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
l
p
h
a
_
i
m
a
g
e
s
:
 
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
a
l
p
h
a
_
i
m
a
g
e
_
a
s
s
e
t
s
:
:
A
l
p
h
a
I
m
a
g
e
C
a
t
a
l
o
g
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
s
:
 
B
T
r
e
e
M
a
p
:
:
n
e
w
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
_
b
y
_
h
a
n
d
l
e
:
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
u
n
i
t
_
s
h
p
_
r
e
a
d
_
s
t
a
t
e
s
:
 
B
T
r
e
e
M
a
p
:
:
n
e
w
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
m
i
s
s
i
o
n
_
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
 
T
h
e
 
b
o
u
n
d
a
r
y
-
s
e
n
s
i
t
i
v
e
 
R
u
l
e
s
L
a
y
e
r
S
t
a
c
k
 
h
a
s
h
.
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
r
c
e
_
i
n
i
_
h
a
s
h
:
 
p
r
o
c
e
s
s
e
d
.
c
o
n
t
e
n
t
_
h
a
s
h
(
)
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
r
e
b
u
i
l
d
_
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
s
(
)
;
 
 
 
 
 
 
 
 
O
k
(
r
u
l
e
s
)
 
 
 
 
}
}
/
/
/
 
P
a
r
s
e
 
a
 
t
y
p
e
 
r
e
g
i
s
t
r
y
 
s
e
c
t
i
o
n
 
(
e
.
g
.
,
 
[
I
n
f
a
n
t
r
y
T
y
p
e
s
]
)
 
i
n
t
o
 
a
 
l
i
s
t
 
o
f
 
I
D
s
.
/
/
/
/
/
/
 
R
e
g
i
s
t
r
y
 
s
e
c
t
i
o
n
s
 
u
s
e
 
n
u
m
b
e
r
e
d
 
k
e
y
s
:
 
`
0
=
E
1
`
,
 
`
1
=
E
2
`
,
 
.
.
.
/
/
/
 
R
e
t
u
r
n
s
 
e
m
p
t
y
 
V
e
c
 
i
f
 
t
h
e
 
s
e
c
t
i
o
n
 
d
o
e
s
n
'
t
 
e
x
i
s
t
.
f
n
 
p
a
r
s
e
_
r
e
g
i
s
t
r
y
(
i
n
i
:
 
&
I
n
i
F
i
l
e
,
 
s
e
c
t
i
o
n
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
 
V
e
c
<
S
t
r
i
n
g
>
 
{
 
 
 
 
m
a
t
c
h
 
i
n
i
.
s
e
c
t
i
o
n
(
s
e
c
t
i
o
n
_
n
a
m
e
)
 
{
 
 
 
 
 
 
 
 
S
o
m
e
(
s
e
c
t
i
o
n
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
E
v
e
r
y
 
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
 
N
a
t
i
v
e
R
u
l
e
s
R
e
g
i
s
t
r
y
S
t
a
t
e
:
:
f
i
n
i
s
h
'
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
p
r
o
j
e
c
t
e
d
 
s
t
o
r
e
d
 
I
D
s
.
 
T
h
e
 
o
r
i
g
i
n
a
l
 
r
e
g
i
s
t
r
y
 
R
e
a
d
S
t
r
i
n
g
3
2
 
a
n
d
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
o
n
s
t
r
u
c
t
o
r
4
1
0
8
0
0
 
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
 
a
l
r
e
a
d
y
 
r
a
n
 
t
h
e
r
e
.
 
R
e
-
r
e
a
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
m
 
w
o
u
l
d
 
t
r
i
m
 
v
a
l
i
d
 
l
i
s
t
-
c
r
e
a
t
e
d
 
I
D
s
 
s
u
c
h
 
a
s
 
"
 
T
W
O
"
 
a
n
d
 
l
o
s
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
T
y
p
e
 
p
o
i
n
t
e
r
 
i
d
e
n
t
i
t
y
 
r
e
t
a
i
n
e
d
 
b
y
 
C
o
u
n
t
r
y
 
v
e
t
e
r
a
n
 
l
i
s
t
s
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
a
w
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
g
i
s
t
r
y
_
i
d
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
l
t
e
r
(
|
v
a
l
u
e
|
 
!
v
a
l
u
e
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
s
t
r
:
:
t
o
_
o
w
n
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
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
y
p
e
C
l
a
s
s
 
i
d
e
n
t
i
t
y
 
i
s
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
f
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
.
 
P
r
e
s
e
r
v
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
e
c
l
a
r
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
 
w
h
i
l
e
 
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
 
f
i
r
s
t
 
s
p
e
l
l
i
n
g
 
o
f
 
a
n
 
i
d
e
n
t
i
t
y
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
n
:
 
s
t
d
:
:
c
o
l
l
e
c
t
i
o
n
s
:
:
H
a
s
h
S
e
t
<
S
t
r
i
n
g
>
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
d
:
:
c
o
l
l
e
c
t
i
o
n
s
:
:
H
a
s
h
S
e
t
:
:
w
i
t
h
_
c
a
p
a
c
i
t
y
(
r
a
w
.
l
e
n
(
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
e
f
o
r
e
 
=
 
r
a
w
.
l
e
n
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
e
d
u
p
e
d
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
r
a
w
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
l
t
e
r
(
|
i
d
|
 
s
e
e
n
.
i
n
s
e
r
t
(
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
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
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
e
m
o
v
e
d
 
=
 
b
e
f
o
r
e
 
-
 
d
e
d
u
p
e
d
.
l
e
n
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
r
e
m
o
v
e
d
 
>
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
R
e
g
i
s
t
r
y
 
[
{
}
]
:
 
r
e
m
o
v
e
d
 
{
}
 
d
u
p
l
i
c
a
t
e
 
e
n
t
r
i
e
s
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
c
t
i
o
n
_
n
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
m
o
v
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
d
e
d
u
p
e
d
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
N
o
n
e
 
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
R
e
g
i
s
t
r
y
 
s
e
c
t
i
o
n
 
[
{
}
]
 
n
o
t
 
f
o
u
n
d
 
i
n
 
r
u
l
e
s
.
i
n
i
"
,
 
s
e
c
t
i
o
n
_
n
a
m
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
}
}
s
t
r
u
c
t
 
P
r
o
j
e
c
t
e
d
C
o
u
n
t
r
y
S
i
d
e
R
e
g
i
s
t
r
y
 
{
 
 
 
 
r
u
l
e
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
C
o
u
n
t
r
y
R
u
l
e
s
>
,
 
 
 
 
c
o
u
n
t
r
y
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
C
o
u
n
t
r
y
I
d
x
>
,
 
 
 
 
s
i
d
e
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
s
i
d
e
_
e
x
t
e
n
s
i
o
n
s
:
 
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
r
u
l
e
s
:
:
a
r
e
s
_
s
i
d
e
_
e
x
t
e
n
s
i
o
n
:
:
A
r
e
s
S
i
d
e
E
x
t
e
n
s
i
o
n
>
,
 
 
 
 
s
i
d
e
_
i
n
d
i
c
e
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
S
i
d
e
I
d
x
>
,
 
 
 
 
c
o
u
n
t
r
y
_
s
i
d
e
s
:
 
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
S
i
d
e
I
d
x
>
>
,
}
/
/
/
 
A
 
g
a
m
e
p
l
a
y
 
p
r
o
j
e
c
t
i
o
n
 
o
f
 
t
h
e
 
o
n
e
 
l
i
v
e
 
n
a
t
i
v
e
 
r
e
g
i
s
t
r
y
.
 
R
e
a
d
S
i
d
e
s
6
7
2
4
4
0
/
/
/
 
a
n
d
 
C
o
u
n
t
r
y
5
1
1
8
5
0
 
a
l
r
e
a
d
y
 
m
a
d
e
 
e
v
e
r
y
 
a
l
l
o
c
a
t
i
o
n
 
a
n
d
 
s
i
d
e
 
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
 
i
n
/
/
/
 
r
e
a
c
h
e
d
-
p
a
s
s
 
o
r
d
e
r
;
 
r
e
c
o
n
s
t
r
u
c
t
i
n
g
 
t
h
o
s
e
 
d
e
c
i
s
i
o
n
s
 
f
r
o
m
 
m
e
r
g
e
d
 
t
e
x
t
 
w
o
u
l
d
/
/
/
 
i
n
v
e
n
t
 
C
o
u
n
t
r
i
e
s
,
 
l
o
s
e
 
p
r
i
o
r
 
S
i
d
e
 
v
e
c
t
o
r
s
 
a
n
d
 
c
h
a
n
g
e
 
a
l
l
o
c
a
t
i
o
n
 
c
h
r
o
n
o
l
o
g
y
.
f
n
 
p
r
o
j
e
c
t
_
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
<
'
a
>
(
 
 
 
 
c
o
u
n
t
r
i
e
s
:
 
i
m
p
l
 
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
 
C
o
u
n
t
r
y
P
r
o
j
e
c
t
i
o
n
<
'
a
>
>
,
 
 
 
 
s
i
d
e
s
:
 
i
m
p
l
 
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
 
S
i
d
e
P
r
o
j
e
c
t
i
o
n
<
'
a
>
>
,
)
 
-
>
 
P
r
o
j
e
c
t
e
d
C
o
u
n
t
r
y
S
i
d
e
R
e
g
i
s
t
r
y
 
{
 
 
 
 
l
e
t
 
s
i
d
e
s
 
=
 
s
i
d
e
s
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
V
e
c
<
_
>
>
(
)
;
 
 
 
 
l
e
t
 
s
i
d
e
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
 
=
 
s
i
d
e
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
(
i
d
,
 
_
)
|
 
(
*
i
d
)
.
t
o
_
o
w
n
e
d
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
 
 
 
 
/
/
 
E
v
e
r
y
 
a
l
l
o
c
a
t
e
d
 
S
i
d
e
 
o
w
n
s
 
i
t
s
 
A
r
e
s
 
e
x
t
e
n
s
i
o
n
 
w
h
e
n
 
t
h
e
 
R
u
l
e
s
 
w
e
r
e
 
r
e
a
d
 
 
 
 
/
/
 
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
,
 
a
n
d
 
n
o
n
e
 
d
o
e
s
 
w
h
e
n
 
t
h
e
y
 
w
e
r
e
 
r
e
a
d
 
t
h
e
 
s
t
o
c
k
 
w
a
y
.
 
 
 
 
l
e
t
 
s
i
d
e
_
e
x
t
e
n
s
i
o
n
s
 
=
 
s
i
d
e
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
(
_
,
 
e
x
t
e
n
s
i
o
n
)
|
 
e
x
t
e
n
s
i
o
n
.
c
l
o
n
e
d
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
 
 
 
 
l
e
t
 
m
u
t
 
s
i
d
e
_
i
n
d
i
c
e
s
 
=
 
H
a
s
h
M
a
p
:
:
w
i
t
h
_
c
a
p
a
c
i
t
y
(
s
i
d
e
_
i
d
s
.
l
e
n
(
)
)
;
 
 
 
 
f
o
r
 
(
i
n
d
e
x
,
 
i
d
)
 
i
n
 
s
i
d
e
_
i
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
 
{
 
 
 
 
 
 
 
 
s
i
d
e
_
i
n
d
i
c
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
_
i
n
s
e
r
t
_
w
i
t
h
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
i
d
e
I
d
x
(
u
8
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
i
n
d
e
x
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
I
D
E
_
L
I
M
I
T
 
k
e
e
p
s
 
t
h
e
 
S
i
d
e
 
r
e
g
i
s
t
r
y
 
w
i
t
h
i
n
 
u
8
"
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
m
u
t
 
c
o
u
n
t
r
y
_
i
d
s
 
=
 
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
 
 
 
 
l
e
t
 
m
u
t
 
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
 
=
 
L
o
o
k
u
p
M
a
p
:
:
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
 
 
 
 
l
e
t
 
m
u
t
 
c
o
u
n
t
r
y
_
s
i
d
e
s
 
=
 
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
 
 
 
 
l
e
t
 
m
u
t
 
r
u
l
e
s
 
=
 
H
a
s
h
M
a
p
:
:
n
e
w
(
)
;
 
 
 
 
f
o
r
 
(
i
d
,
 
s
e
c
t
i
o
n
,
 
c
o
l
o
r
,
 
s
i
d
e
,
 
p
a
r
e
n
t
,
 
v
e
t
e
r
a
n
)
 
i
n
 
c
o
u
n
t
r
i
e
s
 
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
 
C
o
u
n
t
r
y
I
d
x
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
c
o
u
n
t
r
y
_
i
d
s
.
l
e
n
(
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
C
O
U
N
T
R
Y
_
L
I
M
I
T
 
k
e
e
p
s
 
t
h
e
 
C
o
u
n
t
r
y
 
r
e
g
i
s
t
r
y
 
w
i
t
h
i
n
 
u
1
6
"
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
i
d
s
.
p
u
s
h
(
i
d
.
t
o
_
o
w
n
e
d
(
)
)
;
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
_
i
n
s
e
r
t
(
i
n
d
e
x
)
;
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
s
i
d
e
s
.
p
u
s
h
(
(
s
i
d
e
 
>
=
 
0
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
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
d
e
x
 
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
s
i
d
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
n
o
n
n
e
g
a
t
i
v
e
 
S
i
d
e
 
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
!
(
i
n
d
e
x
 
<
 
s
i
d
e
_
i
d
s
.
l
e
n
(
)
,
 
"
r
e
t
a
i
n
e
d
 
C
o
u
n
t
r
y
 
S
i
d
e
 
e
x
i
s
t
s
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
S
i
d
e
I
d
x
(
u
8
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
s
i
d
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
S
I
D
E
_
L
I
M
I
T
 
k
e
e
p
s
 
t
h
e
 
S
i
d
e
 
r
e
g
i
s
t
r
y
 
w
i
t
h
i
n
 
u
8
"
)
)
 
 
 
 
 
 
 
 
}
)
)
;
 
 
 
 
 
 
 
 
r
u
l
e
s
.
e
n
t
r
y
(
i
d
.
t
o
_
o
w
n
e
d
(
)
)
.
o
r
_
i
n
s
e
r
t
_
w
i
t
h
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
f
i
e
l
d
s
 
=
 
C
o
u
n
t
r
y
R
u
l
e
s
:
:
f
r
o
m
_
i
n
i
_
s
e
c
t
i
o
n
(
s
e
c
t
i
o
n
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
i
e
l
d
s
.
c
o
l
o
r
_
s
c
h
e
m
e
 
=
 
c
o
l
o
r
;
 
 
 
 
 
 
 
 
 
 
 
 
f
i
e
l
d
s
.
p
a
r
e
n
t
_
c
o
u
n
t
r
y
 
=
 
p
a
r
e
n
t
.
t
o
_
o
w
n
e
d
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
i
e
l
d
s
.
v
e
t
e
r
a
n
_
t
y
p
e
s
 
=
 
v
e
t
e
r
a
n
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
a
r
e
s
_
s
w
i
t
c
h
:
:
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
i
e
l
d
s
.
p
r
e
s
e
n
t
a
t
i
o
n
 
=
 
v
e
t
e
r
a
n
.
p
r
e
s
e
n
t
a
t
i
o
n
(
)
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
i
e
l
d
s
.
p
a
r
a
d
r
o
p
 
=
 
v
e
t
e
r
a
n
.
p
a
r
a
d
r
o
p
(
)
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
i
e
l
d
s
.
p
o
w
e
r
_
p
l
a
n
t
s
 
=
 
v
e
t
e
r
a
n
.
p
o
w
e
r
_
p
l
a
n
t
s
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
i
e
l
d
s
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
}
 
 
 
 
P
r
o
j
e
c
t
e
d
C
o
u
n
t
r
y
S
i
d
e
R
e
g
i
s
t
r
y
 
{
 
 
 
 
 
 
 
 
r
u
l
e
s
,
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
i
d
s
,
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
,
 
 
 
 
 
 
 
 
s
i
d
e
_
i
d
s
,
 
 
 
 
 
 
 
 
s
i
d
e
_
e
x
t
e
n
s
i
o
n
s
,
 
 
 
 
 
 
 
 
s
i
d
e
_
i
n
d
i
c
e
s
,
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
_
s
i
d
e
s
,
 
 
 
 
}
}
/
/
/
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
r
e
g
i
s
t
r
y
:
 
t
h
e
 
f
l
y
i
n
g
-
d
e
b
r
i
s
 
t
y
p
e
s
 
a
 
d
e
a
t
h
 
t
h
r
o
w
s
.
/
/
/
/
/
/
 
R
e
g
i
s
t
r
y
 
o
r
d
e
r
 
i
s
 
t
h
e
 
i
d
 
o
r
d
e
r
,
 
e
x
a
c
t
l
y
 
a
s
 
f
o
r
 
p
a
r
t
i
c
l
e
s
 
a
n
d
 
p
a
r
t
i
c
l
e
/
/
/
 
s
y
s
t
e
m
s
,
 
b
e
c
a
u
s
e
 
`
D
e
b
r
i
s
T
y
p
e
s
=
`
 
a
n
d
 
`
S
p
a
w
n
s
=
`
 
r
e
s
o
l
v
e
 
b
y
 
n
a
m
e
 
a
n
d
 
t
h
e
 
i
d
s
/
/
/
 
a
r
e
 
h
a
s
h
e
d
.
/
/
/
/
/
/
 
N
a
t
i
v
e
 
R
e
a
d
V
o
x
e
l
A
n
i
m
s
6
7
2
9
2
0
 
a
l
l
o
c
a
t
e
s
 
e
v
e
r
y
 
l
i
s
t
e
d
 
i
d
e
n
t
i
t
y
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
/
/
/
 
c
o
n
s
t
r
u
c
t
o
r
-
o
n
l
y
 
e
n
t
r
i
e
s
;
 
t
h
e
 
r
e
t
a
i
n
e
d
 
p
r
o
c
e
s
s
o
r
 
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
a
t
 
e
x
a
c
t
 
o
r
d
e
r
.
f
n
 
p
a
r
s
e
_
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
(
 
 
 
 
p
r
o
c
e
s
s
e
d
:
 
&
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
s
,
)
 
-
>
 
(
V
e
c
<
V
o
x
e
l
A
n
i
m
T
y
p
e
>
,
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
>
)
 
{
 
 
 
 
l
e
t
 
t
y
p
e
s
:
 
V
e
c
<
_
>
 
=
 
p
r
o
c
e
s
s
e
d
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
_
p
r
o
j
e
c
t
i
o
n
s
(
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
 
 
 
 
l
e
t
 
m
u
t
 
b
y
_
n
a
m
e
 
=
 
H
a
s
h
M
a
p
:
:
n
e
w
(
)
;
 
 
 
 
f
o
r
 
(
i
n
d
e
x
,
 
k
i
n
d
)
 
i
n
 
t
y
p
e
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
 
{
 
 
 
 
 
 
 
 
b
y
_
n
a
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
k
i
n
d
.
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
_
i
n
s
e
r
t
(
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
(
i
n
d
e
x
 
a
s
 
u
3
2
)
)
;
 
 
 
 
}
 
 
 
 
(
t
y
p
e
s
,
 
b
y
_
n
a
m
e
)
}
/
/
/
 
S
y
s
t
e
m
 
a
l
l
o
c
a
t
i
o
n
s
 
r
e
t
a
i
n
 
t
h
e
i
r
 
o
w
n
 
b
o
d
y
 
a
n
d
 
d
i
r
e
c
t
 
H
o
l
d
s
W
h
a
t
 
i
n
d
e
x
.
f
n
 
p
a
r
s
e
_
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
(
 
 
 
 
p
r
o
c
e
s
s
e
d
:
 
&
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
s
,
)
 
-
>
 
(
 
 
 
 
V
e
c
<
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
>
,
 
 
 
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
>
,
)
 
{
 
 
 
 
l
e
t
 
t
y
p
e
s
:
 
V
e
c
<
_
>
 
=
 
p
r
o
c
e
s
s
e
d
.
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
_
p
r
o
j
e
c
t
i
o
n
s
(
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
 
 
 
 
l
e
t
 
m
u
t
 
b
y
_
n
a
m
e
 
=
 
H
a
s
h
M
a
p
:
:
w
i
t
h
_
c
a
p
a
c
i
t
y
(
t
y
p
e
s
.
l
e
n
(
)
)
;
 
 
 
 
f
o
r
 
(
i
n
d
e
x
,
 
s
y
s
t
e
m
)
 
i
n
 
t
y
p
e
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
 
{
 
 
 
 
 
 
 
 
b
y
_
n
a
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
s
y
s
t
e
m
.
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
_
i
n
s
e
r
t
(
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
(
i
n
d
e
x
 
a
s
 
u
3
2
)
)
;
 
 
 
 
}
 
 
 
 
(
t
y
p
e
s
,
 
b
y
_
n
a
m
e
)
}
i
m
p
l
 
R
u
l
e
S
e
t
 
{
 
 
 
 
/
/
/
 
H
o
u
s
e
T
y
p
e
 
M
u
l
t
i
p
l
a
y
 
e
l
i
g
i
b
i
l
i
t
y
 
f
r
o
m
 
t
h
e
 
s
a
m
e
 
r
e
t
a
i
n
e
d
 
C
o
u
n
t
r
y
 
b
o
d
y
 
 
 
 
/
/
/
 
a
s
 
g
a
m
e
p
l
a
y
.
4
E
3
A
0
0
 
a
l
s
o
 
r
e
q
u
i
r
e
s
 
a
 
s
u
p
p
o
r
t
e
d
 
i
n
d
e
x
 
a
n
d
 
n
o
n
e
m
p
t
y
 
 
 
 
/
/
/
 
l
o
c
a
l
i
z
e
d
 
U
I
N
a
m
e
;
 
t
h
e
 
a
p
p
 
c
a
t
a
l
o
g
 
o
w
n
s
 
t
h
a
t
 
p
r
e
s
e
n
t
a
t
i
o
n
 
c
h
e
c
k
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
 
r
e
f
r
e
s
h
_
c
o
u
n
t
r
y
_
s
i
d
e
_
p
r
o
j
e
c
t
i
o
n
<
'
a
>
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
c
o
u
n
t
r
i
e
s
:
 
i
m
p
l
 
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
 
C
o
u
n
t
r
y
P
r
o
j
e
c
t
i
o
n
<
'
a
>
>
,
 
 
 
 
 
 
 
 
s
i
d
e
s
:
 
i
m
p
l
 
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
 
S
i
d
e
P
r
o
j
e
c
t
i
o
n
<
'
a
>
>
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
r
o
j
e
c
t
i
o
n
 
=
 
p
r
o
j
e
c
t
_
c
o
u
n
t
r
y
_
s
i
d
e
_
r
e
g
i
s
t
r
y
(
c
o
u
n
t
r
i
e
s
,
 
s
i
d
e
s
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
r
i
e
s
 
=
 
p
r
o
j
e
c
t
i
o
n
.
r
u
l
e
s
;
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
r
y
_
i
d
s
 
=
 
p
r
o
j
e
c
t
i
o
n
.
c
o
u
n
t
r
y
_
i
d
s
;
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
 
=
 
p
r
o
j
e
c
t
i
o
n
.
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
;
 
 
 
 
 
 
 
 
s
e
l
f
.
s
i
d
e
_
i
d
s
 
=
 
p
r
o
j
e
c
t
i
o
n
.
s
i
d
e
_
i
d
s
;
 
 
 
 
 
 
 
 
s
e
l
f
.
s
i
d
e
_
e
x
t
e
n
s
i
o
n
s
 
=
 
p
r
o
j
e
c
t
i
o
n
.
s
i
d
e
_
e
x
t
e
n
s
i
o
n
s
;
 
 
 
 
 
 
 
 
s
e
l
f
.
s
i
d
e
_
i
n
d
i
c
e
s
 
=
 
p
r
o
j
e
c
t
i
o
n
.
s
i
d
e
_
i
n
d
i
c
e
s
;
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
r
y
_
s
i
d
e
s
 
=
 
p
r
o
j
e
c
t
i
o
n
.
c
o
u
n
t
r
y
_
s
i
d
e
s
;
 
 
 
 
 
 
 
 
s
e
l
f
.
p
r
o
j
e
c
t
_
h
o
u
s
e
_
m
a
s
k
s
(
)
;
 
 
 
 
}
}
#[cfg(all(test, tests_rules_o_z))]
mod tests {
    use super::*;
    use crate::rules::foundation::Foundation;

    #[test]
    fn a_shared_name_keeps_building_foundation_in_its_own_category() {
        let ini = IniFile::from_str(
            "[VehicleTypes]\n0=Shared\n1=SHARED\n[BuildingTypes]\n0=Shared\n\
             [Shared]\nStrength=100\n",
        );
        let art = IniFile::from_str("[Shared]\nFoundation=2x2\n");
        let rules = RuleSet::from_ini_with_fixed_art_for_test(&ini, &art).expect("the rules read");
        let vehicle = rules
            .object_in_category(ObjectCategory::Vehicle, "Shared")
            .expect("the vehicle reads");
        let building = rules
            .object_in_category(ObjectCategory::Building, "Shared")
            .expect("the building reads");
        assert_eq!(rules.object_count(), 2);
        assert_eq!(vehicle.foundation, Foundation::default());
        assert_eq!(building.foundation, Foundation::from("2x2"));
    }

    #[test]
    fn warhead_handles_follow_the_registry_order() {
        const COUNT: usize = 12;
        let mut text = String::from("[Warheads]\n");
        for index in 0..COUNT {
            text.push_str(&format!("{index}=Head{}\n", COUNT - index));
        }
        for number in 1..=COUNT {
            text.push_str(&format!("[Head{number}]\nVerses=100%\n"));
        }
        let ini = IniFile::from_str(&text);
        let first = RuleSet::from_ini(&ini).expect("the rules read");
        let second = RuleSet::from_ini(&ini).expect("the rules read");
        for index in 0..COUNT {
            let name = format!("Head{}", COUNT - index);
            let first_handle = first.warhead_handle(&name).expect("the warhead reads");
            let second_handle = second.warhead_handle(&name).expect("the warhead reads");
            assert_eq!(first_handle, second_handle, "{name} across loads");
            assert_eq!(first_handle.0 as usize, index, "{name} in registry order");
        }
    }

    #[test]
    fn projectile_handles_follow_the_weapons_that_name_them() {
        const COUNT: usize = 12;
        let mut text = String::from("[VehicleTypes]\n");
        for index in 0..=COUNT {
            text.push_str(&format!("{index}=Unit{index}\n"));
        }
        for index in 0..COUNT {
            let number = COUNT - index;
            text.push_str(&format!(
                "[Unit{index}]\nPrimary=Weapon{index}\n\
                 [Weapon{index}]\nDamage=10\nProjectile=Proj{number}\n\
                 [Proj{number}]\nAA=yes\n",
            ));
        }
        text.push_str(&format!(
            "[Unit{COUNT}]\nPrimary=Repeat\n[Repeat]\nDamage=10\nProjectile=Proj{COUNT}\n",
        ));
        let ini = IniFile::from_str(&text);
        let first = RuleSet::from_ini(&ini).expect("the rules read");
        let second = RuleSet::from_ini(&ini).expect("the rules read");
        for index in 0..COUNT {
            let name = format!("Proj{}", COUNT - index);
            let first_handle = first
                .projectile_handle(&name)
                .expect("the projectile reads");
            let second_handle = second
                .projectile_handle(&name)
                .expect("the projectile reads");
            assert_eq!(first_handle, second_handle, "{name} across loads");
            assert_eq!(first_handle.0 as usize, index, "{name} in weapon order");
        }
        assert_eq!(first.projectile_types.len(), COUNT);
    }
}
