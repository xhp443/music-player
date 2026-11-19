/**
 * 编译期断言：`Sub` 必须被 `Super` 包含。
 *
 * 满足时返回 `Sub` 本身，不满足时退化为 `never`，赋值处即可看到错误，
 * 适合用来校验两个已存在的类型之间的关系。
 */
type AssertContains<Super, Sub> = Contains<Super, Sub> extends true ? Sub : never

/**
 * 把「`Sub` 必须被 `Super` 包含」写成泛型约束，并原样返回 `Sub`。
 *
 * `Sub` 缺省为 `Super`（不收窄），传了 `Super` 之外的成员会直接编译报错。
 */
type Constrained<Super, Sub extends Super = Super> = Sub

/**
 * 判断 `Super` 是否包含 `Sub`，结果是字面量 `true` / `false`。
 *
 * 用元组包裹条件类型以关闭分配律，让联合类型整体参与判断，而不是逐项判断。
 */
type Contains<Super, Sub> = [Sub] extends [Super] ? true : false
