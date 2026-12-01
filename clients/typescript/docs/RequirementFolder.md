
# RequirementFolder


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`direct_requirement_count` | number
`id` | string
`name` | string
`parent_id` | string
`project_id` | string
`requirement_count` | number
`sort_order` | number
`updated_at` | Date

## Example

```typescript
import type { RequirementFolder } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "direct_requirement_count": null,
  "id": null,
  "name": null,
  "parent_id": null,
  "project_id": null,
  "requirement_count": null,
  "sort_order": null,
  "updated_at": null,
} satisfies RequirementFolder

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RequirementFolder
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


