
# FieldMapping

Field mapping from source columns/keys to Vulyk case fields.

## Properties

Name | Type
------------ | -------------
`automation_id` | string
`custom_fields` | { [key: string]: string; }
`description` | string
`key` | string
`precondition` | string
`priority` | string
`status` | string
`steps` | string
`suite` | string
`title` | string

## Example

```typescript
import type { FieldMapping } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_id": null,
  "custom_fields": null,
  "description": null,
  "key": null,
  "precondition": null,
  "priority": null,
  "status": null,
  "steps": null,
  "suite": null,
  "title": null,
} satisfies FieldMapping

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as FieldMapping
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


