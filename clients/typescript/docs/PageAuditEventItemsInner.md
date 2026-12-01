
# PageAuditEventItemsInner

One row from `audit_events` (operator / security trail).

## Properties

Name | Type
------------ | -------------
`action` | string
`actor_user_id` | string
`created_at` | Date
`details` | any
`id` | string
`resource_id` | string
`resource_type` | string

## Example

```typescript
import type { PageAuditEventItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "action": null,
  "actor_user_id": null,
  "created_at": null,
  "details": null,
  "id": null,
  "resource_id": null,
  "resource_type": null,
} satisfies PageAuditEventItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageAuditEventItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


