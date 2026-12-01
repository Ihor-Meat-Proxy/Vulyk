
# Project


## Properties

Name | Type
------------ | -------------
`case_key_prefix` | string
`ci_unmatched_policy` | string
`created_at` | Date
`description` | string
`id` | string
`is_sample` | boolean
`key` | string
`name` | string
`next_case_number` | number
`updated_at` | Date

## Example

```typescript
import type { Project } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_key_prefix": null,
  "ci_unmatched_policy": null,
  "created_at": null,
  "description": null,
  "id": null,
  "is_sample": null,
  "key": null,
  "name": null,
  "next_case_number": null,
  "updated_at": null,
} satisfies Project

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as Project
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


